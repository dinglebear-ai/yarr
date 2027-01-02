# Plugins

A plugin gives your AI app what it needs to work with your media apps. Pick one:

| You want | Plugin | What it needs |
|---|---|---|
| All your media apps, with everything Yarr can do | [`yarr`](yarr/README.md) | Node.js |
| One app, such as only Sonarr | [`sonarr`](sonarr/README.md), [`radarr`](radarr/README.md), [`prowlarr`](prowlarr/README.md), [`seerr`](seerr/README.md), [`sabnzbd`](sabnzbd/README.md), [`qbittorrent`](qbittorrent/README.md), [`plex`](plex/README.md), [`jellyfin`](jellyfin/README.md), [`tautulli`](tautulli/README.md), [`tracearr`](tracearr/README.md) or [`bazarr`](bazarr/README.md) | `curl`, `jq`, `bash` and Node.js. `seerr` only needs Node.js |

In Claude Code:

```text
/plugin marketplace add dinglebear-ai/yarr
/plugin install yarr@yarr
```

For a small one, use its name, such as `/plugin install sonarr@yarr`.

The `yarr` plugin starts Yarr itself, through npm, with the version that fits the plugin:
`@dinglebear/yarr@3.1.2`. The small ones don't use Yarr. They have a skill, which tells your AI app
how to talk to the app, and scripts that do it. `yarr` has those skills too, for when Yarr itself
doesn't start.

You can use `yarr` and small ones together. They share the same settings files.

[The plugin guide](../docs/PLUGINS.md) explains Codex, Gemini, and how to change a plugin.
