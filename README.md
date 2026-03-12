# Claude Code Usage

A Python script that reads Claude Code session JSONL files to compute real-time daily token consumption. Designed to feed an ESP32-based device that displays usage on screen.

## Usage

```bash
python3 get_usage.py            # today's usage
python3 get_usage.py 2026-03-11 # specific date
```

## Output

```json
{
  "date": "2026-03-12",
  "total_output_tokens": 78283,
  "total_input_tokens": 38987,
  "total_cache_read_tokens": 36482745,
  "total_cache_creation_tokens": 2516519,
  "output_by_model": {
    "opus": 66710,
    "haiku": 11573
  },
  "messages": 481,
  "sessions": 3
}
```

## How It Works

Scans all `~/.claude/projects/**/*.jsonl` session files for `assistant` messages matching the target date. Each message contains a `usage` object with token counts and model info. Unlike `~/.claude/stats-cache.json` (which can lag days behind), this gives real-time results.

## Requirements

Python 3.10+ (stdlib only, no dependencies).
