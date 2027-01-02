---
title: "Plugins"
created: 2026-05-22
updated: 2027-01-02
---

# Plugins

This repo has 12 plugins for Claude Code, Codex and Gemini: one for Yarr, and 11 small ones for a
single app. [The list](../plugins/README.md) helps you choose, and each has its own README.

New servers use `atomic` mode. Older launchers that explicitly request `flat` keep one tool per app.

## Codex and Gemini

Codex and Gemini don't ask for your settings in the same way as Claude Code.

**The `yarr` plugin.** In Codex, it reads your settings from `~/.yarr/.env`, like the command does.
[The first steps](QUICKSTART.md) show what to put there. In Gemini, it takes the settings that
Gemini asks for.

**The small plugins,** and the same skills inside `yarr`, read a file. Claude Code writes it for
you. In Codex and Gemini, make it yourself. For Sonarr it is `~/.config/lab-sonarr/config.json`:

```json
{
  "SONARR_URL": "http://localhost:8989",
  "SONARR_API_KEY": "your key"
}
```

Use the names from the plugin's README, in capitals. Then keep others out:

```bash
chmod 600 ~/.config/lab-sonarr/config.json
```

## On a Mac

The small plugins need `bash` 4.2, and macOS comes with an older one. Seerr's is fine, because it
only uses Node.js. For the others:

```bash
brew install bash jq
```

Most of the scripts start the `bash` of macOS, even after that. If you see `declare: -g: invalid
option`, ask your AI app to put `bash` in front, such as `bash ./scripts/sonarr.sh config`.
For qBittorrent you also need the `grep` from `brew install grep`, in front of the one from macOS in
your `PATH`.

The `yarr` plugin doesn't need any of this.

## Your keys

Claude Code keeps your keys apart from the other settings. A skill can't read them there. So each
plugin has a hook: a small script that runs at the start of a session, and when you change the
settings. It writes them to `~/.config/lab-<app>/config.json`, which only you can read.

- Without settings it writes nothing, so a small plugin can't wipe what `yarr` wrote.
- The skills only take the names they know from that file, and never run what is in it.
- The `yarr` plugin passes the settings straight to Yarr. It only writes the files for its skills.

You can also run the script yourself: `scripts/setup.sh` in a small plugin, and
`scripts/plugin-setup.sh` in `yarr`.

## Change a plugin

| File | What it is for |
|---|---|
| `.claude-plugin/plugin.json` | Claude Code: name, description, and the settings it asks for |
| `.codex-plugin/plugin.json` | Codex: name, description, and the texts and icon in its list |
| `gemini-extension.json` | Gemini: name, description, settings, and for `yarr` how to start it |
| `plugins/yarr/.mcp.json`, `mcp.json` | How Claude Code and Codex start Yarr |
| `hooks/hooks.json`, `scripts/` | Write the settings for the skills |
| `skills/<name>/` | `SKILL.md` tells the AI app what to do. `scripts/` has the commands |
| `assets/icon.png` | The icon, which is a copy from `assets/` in the main folder |

Claude Code finds the plugins in `.claude-plugin/marketplace.json`, and Codex in
`.agents/plugins/marketplace.json`.

Keep to this:

- **No version.** Plugin files must not have a `version`. The marketplace uses the commit.
- **Keep the hooks.** Without them, the skills have no keys.
- **Keep `@dinglebear/yarr@3.1.2` exact.** Never write `latest`. Releases change the number
  everywhere by themselves.
- **No program inside.** The plugins don't contain Yarr itself.
- **Two copies of each skill.** The skill of a small plugin is also in `plugins/yarr/skills/`. Change
  the scripts in both, or a check fails. Keep the README the same too.
- **A new setting** goes in the 3 plugin files, in `.mcp.json`, in `src/cli/setup/plugin.rs` and in
  both setup scripts.
- **A change in `plugins/yarr/`** needs a change on this page, or a check on GitHub fails.

Then check it:

```bash
just validate-plugin
node scripts/test-plugin-distribution.js
node scripts/test-plugin-http.js
node scripts/sync-plugin-manifests.js --check
cargo xtask skill-keys
cargo test --test plugin_contract --test template_invariants
python3 scripts/check-doc-links.py
```

To try it in Claude Code from a copy of this repo:

```bash
claude --plugin-dir ./plugins/yarr
```
