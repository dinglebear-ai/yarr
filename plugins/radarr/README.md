# Radarr plugin

Ask your AI app to look for movies in Radarr, and add and remove them, one by one or a whole
collection.

It talks to Radarr by itself and doesn't need Yarr. If you have several media apps, [the `yarr`
plugin](../yarr/README.md) does them all.

## Set it up

In Claude Code:

```text
/plugin marketplace add dinglebear-ai/yarr
/plugin install radarr@yarr
```

Claude Code then asks for:

| Setting | What to enter |
|---|---|
| `radarr_url` | Radarr's address, such as `http://localhost:7878` |
| `radarr_api_key` | Its API key. Kept secret |
| `radarr_default_quality_profile` | The number of the quality profile for new movies. `config` lists them |

It needs `curl`, `jq`, Node.js and `bash` 4.2 or newer. macOS comes with an older `bash`: see [On a
Mac](../../docs/PLUGINS.md#on-a-mac).

At the start of a session, the plugin writes these to `~/.config/lab-radarr/config.json`, which only
you can read. The skill reads that file. Change the settings in Claude Code, not in the file,
because it is written again.

[The plugin guide](../../docs/PLUGINS.md#codex-and-gemini) covers Codex and Gemini.

## Use it

Ask in your own words. [The skill's README](skills/radarr/README.md) lists what it can do, and where
to find Radarr's API key.
