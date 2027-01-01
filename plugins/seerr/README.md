# Seerr (skills-only plugin)

List, search, create, approve, and decline media requests in Seerr via its REST API. Skills-only, no MCP server required.

This is a **skills-only** plugin (no MCP server). The skill drives the Seerr REST API
directly with `curl`. Install it on its own if all you want is Seerr — no
yarr MCP server required. (For the full media fleet behind one MCP tool, with
these skills bundled as an offline fallback, install the `yarr` plugin instead.)

## Configure

Set these in the plugin settings (`userConfig`), then run `scripts/setup.sh`
to write them to `~/.config/lab-seerr/config.json`, which the skill scripts load
automatically — do not hand-edit or commit credentials.

| Setting | Sensitive | Description |
|---|---|---|
| `seerr_url` | no | Seerr URL |
| `seerr_api_key` | yes | Seerr API key |

## What's inside

- `skills/seerr/` — the Seerr skill (SKILL.md + helper scripts + references)
- `scripts/setup.sh` — bridges plugin settings to the skill config file (run it
  yourself; normally the SessionStart/ConfigChange hook does it)
- `.claude-plugin/plugin.json`, `.codex-plugin/plugin.json`, `gemini-extension.json` — per-platform manifests
