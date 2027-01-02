# Yarr plugin

This plugin starts Yarr for you, so that your AI app can work with Sonarr, Radarr, Plex, qBittorrent
and the rest of your media apps.

## Set it up

It needs [Node.js](https://nodejs.org) 18 or newer. In Claude Code:

```text
/plugin marketplace add dinglebear-ai/yarr
/plugin install yarr@yarr
```

With Claude Code 2.1.275 or newer, one line is enough:

```text
/plugin install yarr --marketplace dinglebear-ai/yarr
```

Claude Code then asks for your settings:

1. In `yarr_services`, name the apps you have, such as `sonarr,radarr,plex`. Without this, Yarr uses
   `sonarr,radarr`.
2. Fill in the address and the key of each of those apps, such as `sonarr_url` and `sonarr_api_key`.
   [Where to find a key](../../README.md#add-your-apps)
3. Leave `server_url`, `api_token` and the other settings about a server as they are. This plugin
   doesn't use them.

Start a new session, and ask "Which media apps can you reach?"

[The plugin guide](../../docs/PLUGINS.md#codex-and-gemini) covers Codex and Gemini.

## What is in it

| File | What it does |
|---|---|
| `.mcp.json`, `mcp.json`, `gemini-extension.json` | Start Yarr with `npx -y @dinglebear/yarr@3.1.2 mcp`, in Claude Code, Codex and Gemini |
| `skills/yarr/` | Teaches your AI app to use Yarr |
| `skills/sonarr/` and 10 more | Talk to one app without Yarr, for when Yarr doesn't start |
| `hooks/`, `scripts/plugin-setup.sh` | Write your settings to `~/.config/lab-<app>/config.json`, where those 11 skills read them. Only you can read these files |
| `monitors/` | Says when a Yarr server on this computer goes down or comes back. See below |

## Know when your server goes down

This is only for people who also run `yarr serve` on the same computer. The plugin then watches port
40070, and tells Claude Code when the server stops or comes back. For this, the command `yarr` must
be [installed](../../README.md#install-it).

Without `yarr` the watcher stops with an error. That doesn't matter: the rest of the plugin works.

## When something is wrong

| What you see | What to do |
|---|---|
| Yarr doesn't start | Run `npx -y @dinglebear/yarr@3.1.2 --version` in a terminal. It shows what is wrong |
| `YARR_PLEX_URL is required for service plex` | `yarr_services` names Plex, but its address is empty. Fill it in, or take the name out |
| An app doesn't answer | See [A media app doesn't answer](../../docs/runbooks/upstream-failures.md) |
| You see every tool twice | You also added Yarr by hand. Remove one of the two |
