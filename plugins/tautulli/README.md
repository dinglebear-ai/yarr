# Tautulli plugin

Ask your AI app to see who watches what on Plex, what is popular, and when people watch. It only
reads.

It talks to Tautulli by itself and doesn't need Yarr. If you have several media apps, [the `yarr`
plugin](../yarr/README.md) does them all.

## Set it up

In Claude Code:

```text
/plugin marketplace add dinglebear-ai/yarr
/plugin install tautulli@yarr
```

Claude Code then asks for:

| Setting | What to enter |
|---|---|
| `tautulli_url` | Tautulli's address, such as `http://localhost:8181` |
| `tautulli_api_key` | Its API key. Kept secret |

It needs `curl`, `jq`, Node.js and `bash` 4.2 or newer. macOS comes with an older `bash`: see [On a
Mac](../../docs/PLUGINS.md#on-a-mac).

At the start of a session, the plugin writes these to `~/.config/lab-tautulli/config.json`, which
only you can read. The skill reads that file. Change the settings in Claude Code, not in the file,
because it is written again.

[The plugin guide](../../docs/PLUGINS.md#codex-and-gemini) covers Codex and Gemini.

## Use it

Ask in your own words. [The skill's README](skills/tautulli/README.md) lists what it can do, and
where to find Tautulli's API key.
