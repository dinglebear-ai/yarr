# Plex plugin

Ask your AI app to see what plays on Plex, search your libraries, and see what is new.

It talks to Plex by itself and doesn't need Yarr. If you have several media apps, [the `yarr`
plugin](../yarr/README.md) does them all.

## Set it up

In Claude Code:

```text
/plugin marketplace add dinglebear-ai/yarr
/plugin install plex@yarr
```

Claude Code then asks for:

| Setting | What to enter |
|---|---|
| `plex_url` | Plex's address, such as `http://localhost:32400` |
| `plex_token` | Your Plex token. Kept secret |

It needs `curl`, `jq`, Node.js and `bash` 4.2 or newer. macOS comes with an older `bash`: see [On a
Mac](../../docs/PLUGINS.md#on-a-mac).

At the start of a session, the plugin writes these to `~/.config/lab-plex/config.json`, which only
you can read. The skill reads that file. Change the settings in Claude Code, not in the file,
because it is written again.

[The plugin guide](../../docs/PLUGINS.md#codex-and-gemini) covers Codex and Gemini.

## Use it

Ask in your own words. [The skill's README](skills/plex/README.md) lists what it can do, and where
to find Plex's token.
