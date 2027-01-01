# Codex Plugin Manifest

This directory contains the Codex manifest for the Yarr MCP plugin. It is the
Codex sibling of `../.claude-plugin/plugin.json` and uses `../mcp.json`. Install Node.js and configure your services before starting Codex. The pinned npm launcher supplies Yarr. This launcher does not require Claude user settings.

Keep these files aligned when editing plugin metadata:

| Surface | File |
|---|---|
| Claude Code manifest | `plugins/yarr/.claude-plugin/plugin.json` |
| Codex manifest | `plugins/yarr/.codex-plugin/plugin.json` |
| Gemini manifest | `plugins/yarr/gemini-extension.json` |
| Codex MCP connection | `plugins/yarr/mcp.json` |
| Shared skill | `plugins/yarr/skills/yarr/SKILL.md` |

Do not add a `version` field to any plugin manifest. The marketplace derives
plugin versions from git commits; explicit versions create duplicate entries.

Yarr exposes both read and write capabilities because `api_post` can trigger
commands in configured upstream services. Credential values must stay in
`userConfig`/settings and server environment variables, never in skill text.
