use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use walkdir::WalkDir;

/// Per-million-token pricing (USD).
struct Pricing {
    input: f64,
    output: f64,
    cache_read: f64,
    cache_create: f64,
}

const OPUS: Pricing = Pricing {
    input: 5.0,
    output: 25.0,
    cache_read: 0.50,
    cache_create: 6.25,
};
const SONNET: Pricing = Pricing {
    input: 3.0,
    output: 15.0,
    cache_read: 0.30,
    cache_create: 3.75,
};
const HAIKU: Pricing = Pricing {
    input: 1.0,
    output: 5.0,
    cache_read: 0.10,
    cache_create: 1.25,
};

fn pricing_for(model: &str) -> &'static Pricing {
    match model {
        "opus" => &OPUS,
        "sonnet" => &SONNET,
        "haiku" => &HAIKU,
        _ => &OPUS, // default same as Python
    }
}

fn simplify_model(model_id: &str) -> String {
    for name in &["opus", "sonnet", "haiku"] {
        if model_id.contains(name) {
            return name.to_string();
        }
    }
    model_id.to_string()
}

#[derive(Default)]
struct ModelTokens {
    input: u64,
    output: u64,
    cache_read: u64,
    cache_create: u64,
}

fn cost(model: &str, t: &ModelTokens) -> f64 {
    let p = pricing_for(model);
    (t.input as f64 * p.input
        + t.output as f64 * p.output
        + t.cache_read as f64 * p.cache_read
        + t.cache_create as f64 * p.cache_create)
        / 1_000_000.0
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

#[derive(Serialize)]
struct Output {
    date: String,
    total_output_tokens: u64,
    total_input_tokens: u64,
    total_cache_read_tokens: u64,
    total_cache_creation_tokens: u64,
    output_by_model: BTreeMap<String, u64>,
    total_cost_usd: f64,
    cost_by_model_usd: BTreeMap<String, f64>,
    messages: u64,
    sessions: u64,
}

fn get_usage(target: &str) -> Output {
    let home = std::env::var("HOME").expect("HOME not set");
    let projects_dir = std::path::PathBuf::from(home)
        .join(".claude")
        .join("projects");

    let mut by_model: BTreeMap<String, ModelTokens> = BTreeMap::new();
    let mut message_count: u64 = 0;
    let mut session_ids: HashSet<String> = HashSet::new();

    if projects_dir.exists() {
        for entry in WalkDir::new(&projects_dir)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
                continue;
            }

            let file = match File::open(path) {
                Ok(f) => f,
                Err(_) => continue,
            };

            for line in BufReader::new(file).lines() {
                let line = match line {
                    Ok(l) => l,
                    Err(_) => continue,
                };

                let obj: serde_json::Value = match serde_json::from_str(&line) {
                    Ok(v) => v,
                    Err(_) => continue,
                };

                if obj.get("type").and_then(|v| v.as_str()) != Some("assistant") {
                    continue;
                }

                let ts = obj
                    .get("timestamp")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if !ts.starts_with(target) {
                    continue;
                }

                let msg = obj.get("message").unwrap_or(&serde_json::Value::Null);
                let usage = msg.get("usage").unwrap_or(&serde_json::Value::Null);
                let model_id = msg
                    .get("model")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown");
                let model = simplify_model(model_id);

                let m = by_model.entry(model).or_default();
                m.input += usage
                    .get("input_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                m.output += usage
                    .get("output_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                m.cache_read += usage
                    .get("cache_read_input_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                m.cache_create += usage
                    .get("cache_creation_input_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                message_count += 1;

                if let Some(sid) = obj.get("sessionId").and_then(|v| v.as_str()) {
                    if !sid.is_empty() {
                        session_ids.insert(sid.to_string());
                    }
                }
            }
        }
    }

    let total_input: u64 = by_model.values().map(|m| m.input).sum();
    let total_output: u64 = by_model.values().map(|m| m.output).sum();
    let total_cache_read: u64 = by_model.values().map(|m| m.cache_read).sum();
    let total_cache_create: u64 = by_model.values().map(|m| m.cache_create).sum();

    let cost_by_model: BTreeMap<String, f64> = by_model
        .iter()
        .map(|(model, t)| (model.clone(), round4(cost(model, t))))
        .collect();

    let total_cost = round4(cost_by_model.values().sum());

    let output_by_model: BTreeMap<String, u64> = by_model
        .iter()
        .map(|(model, t)| (model.clone(), t.output))
        .collect();

    Output {
        date: target.to_string(),
        total_output_tokens: total_output,
        total_input_tokens: total_input,
        total_cache_read_tokens: total_cache_read,
        total_cache_creation_tokens: total_cache_create,
        output_by_model,
        total_cost_usd: total_cost,
        cost_by_model_usd: cost_by_model,
        messages: message_count,
        sessions: session_ids.len() as u64,
    }
}

fn main() {
    let target = std::env::args().nth(1).unwrap_or_else(|| {
        chrono::Local::now().format("%Y-%m-%d").to_string()
    });

    let result = get_usage(&target);
    let json = serde_json::to_string_pretty(&result).expect("failed to serialize JSON");
    println!("{}", json);
}
