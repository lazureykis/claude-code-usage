#!/usr/bin/env python3
"""Read Claude Code token usage from stats-cache.json and output today's summary as JSON."""

import json
import re
import sys
from datetime import date
from pathlib import Path

STATS_FILE = Path.home() / ".claude" / "stats-cache.json"

# Model name simplification: strip version suffixes for display
MODEL_NAME_MAP = {
    "opus": "opus",
    "sonnet": "sonnet",
    "haiku": "haiku",
}


def simplify_model_name(model_id: str) -> str:
    """Turn 'claude-opus-4-6' or 'claude-sonnet-4-5-20250929' into 'opus' / 'sonnet'."""
    for short_name in MODEL_NAME_MAP:
        if short_name in model_id:
            return short_name
    return model_id


def get_usage(target_date: str | None = None) -> dict:
    today = target_date or date.today().isoformat()

    if not STATS_FILE.exists():
        return {"date": today, "total_tokens": 0, "by_model": {}, "messages": 0, "sessions": 0}

    stats = json.loads(STATS_FILE.read_text())

    # Find token data for today
    tokens_by_model: dict[str, int] = {}
    for entry in stats.get("dailyModelTokens", []):
        if entry["date"] == today:
            for model_id, count in entry["tokensByModel"].items():
                name = simplify_model_name(model_id)
                tokens_by_model[name] = tokens_by_model.get(name, 0) + count
            break

    # Find activity data for today
    messages = 0
    sessions = 0
    for entry in stats.get("dailyActivity", []):
        if entry["date"] == today:
            messages = entry.get("messageCount", 0)
            sessions = entry.get("sessionCount", 0)
            break

    return {
        "date": today,
        "total_tokens": sum(tokens_by_model.values()),
        "by_model": tokens_by_model,
        "messages": messages,
        "sessions": sessions,
    }


if __name__ == "__main__":
    target = sys.argv[1] if len(sys.argv) > 1 else None
    result = get_usage(target)
    print(json.dumps(result, indent=2))
