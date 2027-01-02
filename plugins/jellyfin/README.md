# Jellyfin plugin

Ask your AI app to see what plays on Jellyfin, search it, and see its users and libraries.

It talks to Jellyfin by itself and doesn't need Yarr. If you have several media apps, [the `yarr`
plugin](../yarr/README.md) does them all.

## Set it up

In Claude Code:

```text
/plugin marketplace add dinglebear-ai/yarr
/plugin install jellyfin@yarr
```

Claude Code then asks for:

| Setting | What to enter |
|---|---|
| `jellyfin_url` | Jellyfin's address, such as `http://localhost:8096` |
| `jellyfin_api_key` | Its API key. Kept secret |

It needs `curl`, `jq`, Node.js and `bash` 4.2 or newer. macOS comes with an older `bash`: see [On a
Mac](../../docs/PLUGINS.md#on-a-mac).

At the start of a session, the plugin writes these to `~/.config/lab-jellyfin/config.json`, which
only you can read. The skill reads that file. Change the settings in Claude Code, not in the file,
because it is written again.

[The plugin guide](../../docs/PLUGINS.md#codex-and-gemini) covers Codex and Gemini.

## Use it

Ask in your own words. [The skill's README](skills/jellyfin/README.md) lists what it can do, and
where to find Jellyfin's API key.
