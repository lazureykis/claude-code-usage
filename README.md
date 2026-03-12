# Claude Code Usage

A simple Python script to read Claude Code token usage from the local stats cache. Designed to feed an ESP32-based device that displays daily token consumption.

## Usage

```bash
python3 get_usage.py            # today's usage
python3 get_usage.py 2026-02-27 # specific date
```

## Output

```json
{
  "date": "2026-02-27",
  "total_tokens": 191690,
  "by_model": {
    "opus": 155117,
    "sonnet": 36573
  },
  "messages": 9807,
  "sessions": 5
}
```

## Data Source

Reads `~/.claude/stats-cache.json`, which Claude Code maintains locally. The cache is refreshed periodically by Claude Code (e.g. on startup or via `/status`), so data may lag slightly behind real-time usage.

## Requirements

Python 3.10+ (stdlib only, no dependencies).
