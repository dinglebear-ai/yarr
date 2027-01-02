# Seerr plugin

Ask your AI app to search for movies and shows, ask for them, and approve, decline or delete what
others asked for.

It talks to Seerr by itself and doesn't need Yarr. If you have several media apps, [the `yarr`
plugin](../yarr/README.md) does them all.

## Set it up

In Claude Code:

```text
/plugin marketplace add dinglebear-ai/yarr
/plugin install seerr@yarr
```

Claude Code then asks for:

| Setting | What to enter |
|---|---|
| `seerr_url` | Seerr's address, such as `http://localhost:5055` |
| `seerr_api_key` | Its API key. Kept secret |

It needs Node.js 18 or newer.

At the start of a session, the plugin writes these to `~/.config/lab-seerr/config.json`, which only
you can read. The skill reads that file. Change the settings in Claude Code, not in the file,
because it is written again.

[The plugin guide](../../docs/PLUGINS.md#codex-and-gemini) covers Codex and Gemini.

## Use it

Ask in your own words. [The skill's README](skills/seerr/README.md) lists what it can do, and where
to find Seerr's API key.
