#!/usr/bin/env python3
"""Read Claude Code token usage from session JSONL files and output a daily summary as JSON."""

import json
import sys
from collections import defaultdict
from datetime import date
from pathlib import Path

PROJECTS_DIR = Path.home() / ".claude" / "projects"


def simplify_model_name(model_id: str) -> str:
    """Turn 'claude-opus-4-6' or 'claude-sonnet-4-5-20250929' into 'opus' / 'sonnet'."""
    for short_name in ("opus", "sonnet", "haiku"):
        if short_name in model_id:
            return short_name
    return model_id


def get_usage(target_date: str | None = None) -> dict:
    target = target_date or date.today().isoformat()

    output_by_model: dict[str, int] = defaultdict(int)
    total_input = 0
    total_output = 0
    total_cache_read = 0
    total_cache_create = 0
    message_count = 0
    session_ids: set[str] = set()

    if not PROJECTS_DIR.exists():
        return _empty(target)

    for jsonl_file in PROJECTS_DIR.rglob("*.jsonl"):
        try:
            with open(jsonl_file) as f:
                for line in f:
                    obj = json.loads(line)
                    if obj.get("type") != "assistant":
                        continue
                    ts = obj.get("timestamp", "")
                    if not ts.startswith(target):
                        continue

                    msg = obj.get("message", {})
                    usage = msg.get("usage", {})
                    model = simplify_model_name(msg.get("model", "unknown"))

                    inp = usage.get("input_tokens", 0)
                    out = usage.get("output_tokens", 0)
                    cache_read = usage.get("cache_read_input_tokens", 0)
                    cache_create = usage.get("cache_creation_input_tokens", 0)

                    total_input += inp
                    total_output += out
                    total_cache_read += cache_read
                    total_cache_create += cache_create
                    output_by_model[model] += out
                    message_count += 1

                    sid = obj.get("sessionId", "")
                    if sid:
                        session_ids.add(sid)
        except Exception:
            continue

    return {
        "date": target,
        "total_output_tokens": total_output,
        "total_input_tokens": total_input,
        "total_cache_read_tokens": total_cache_read,
        "total_cache_creation_tokens": total_cache_create,
        "output_by_model": dict(output_by_model),
        "messages": message_count,
        "sessions": len(session_ids),
    }


def _empty(target: str) -> dict:
    return {
        "date": target,
        "total_output_tokens": 0,
        "total_input_tokens": 0,
        "total_cache_read_tokens": 0,
        "total_cache_creation_tokens": 0,
        "output_by_model": {},
        "messages": 0,
        "sessions": 0,
    }


if __name__ == "__main__":
    target = sys.argv[1] if len(sys.argv) > 1 else None
    result = get_usage(target)
    print(json.dumps(result, indent=2))
