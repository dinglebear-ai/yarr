![Yarr](https://raw.githubusercontent.com/dinglebear-ai/yarr/main/assets/brand/banner.png)

# yarr

Lets your AI app run your media apps: Sonarr, Radarr, Plex and many more.

Ask your assistant "what's downloading right now?", "add Severance to Sonarr" or "who is
watching Plex?". Yarr passes the question on to the right app and brings back the answer. You
can do the same things by hand with the `yarr` command.

Yarr is an MCP server: a program that gives an AI app new tools. MCP is the standard that apps
such as Claude and Codex use to talk to them.

**It can change and delete things in your apps.** When your AI app wants to delete something,
Yarr asks you first. Adding and changing things happens at once, and so does everything you
type on the command line. Read [Keep it safe](#keep-it-safe) first.

You need at least one of these apps already running. Yarr doesn't replace them:

| What for | Apps |
|---|---|
| Series, films and where to find them | Sonarr, Radarr, Prowlarr, Bazarr (subtitles) |
| Asking for something new | Seerr |
| Watching and listening | Plex, Jellyfin, Silo, Audiobookshelf |
| Downloading | SABnzbd, qBittorrent, MeTube, Shelfmark (books) |
| Seeing who watches what | Tautulli, Tracearr |

## Contents

- [Install it](#install-it)
- [Try it](#try-it)
- [Connect it to your AI app](#connect-it-to-your-ai-app)
- [Add your apps](#add-your-apps)
- [What it can do](#what-it-can-do)
- [Use the command line](#use-the-command-line)
- [Settings](#settings)
- [Who can use it](#who-can-use-it)
- [Keep it safe](#keep-it-safe)
- [Run it all the time](#run-it-all-the-time)
- [When something goes wrong](#when-something-goes-wrong)
- [How it works](#how-it-works)
- [Work on the code](#work-on-the-code)
- [Names](#names)
- [Related servers](#related-servers)
- [More docs](#more-docs)
- [License](#license)

## Install it

Pick one way. If you have Node.js, `npx` is the quickest: it downloads Yarr and runs it.

| Way | Command | Good for |
|---|---|---|
| npx | `npx -y @dinglebear/yarr --help` | Trying it out, and AI apps on your own computer |
| npm | `npm i -g @dinglebear/yarr` | Having the `yarr` command everywhere |
| Install script | `curl -fsSL https://raw.githubusercontent.com/dinglebear-ai/yarr/main/install.sh \| bash` | A computer without Node.js |
| Docker | See [With Docker](#with-docker) | One server that several apps share |
| From source | `cargo build --release` | Working on the code |
| Claude Code plugin | See [Use the plugin](#use-the-plugin) | Typing your addresses and keys into Claude Code's settings |

The ready-made downloads work on Linux (x64), Windows (x64) and Macs with Apple Silicon. Both
npx and the install script compare the download with its checksum.

The install script puts `yarr` in `~/.local/bin`. Set `INSTALL_DIR` to use another folder, and
`YARR_VERSION` to pick a release, such as `v3.1.2`.

When an app starts Yarr for you, name the version, as in `npx -y @dinglebear/yarr@3.1.2 mcp`.
Then it only changes when you change the number. Each npm version downloads the release with the
same number.

### Build it from source

You need Rust 1.99.1 or newer.

```bash
git clone https://github.com/dinglebear-ai/yarr
cd yarr
cargo build --release
./target/release/yarr --help
```

## Try it

This example uses Sonarr. Any other app works the same way, see [Add your apps](#add-your-apps).

### 1. Say where Sonarr is

You find the key in Sonarr under **Settings > General > Security**.

```bash
export YARR_SERVICES=sonarr
export YARR_SONARR_URL=http://192.168.1.5:8989
export YARR_SONARR_API_KEY=your-key
```

### 2. Check that it answers

```bash
npx -y @dinglebear/yarr sonarr status
```

You see Sonarr's version and a few details about it.

### 3. Look something up

This lists your series:

```bash
npx -y @dinglebear/yarr sonarr op get_series
```

## Connect it to your AI app

There are 2 ways to connect:

- **On the same computer (stdio).** The app starts Yarr itself and talks to it directly. This
  is the simplest way.
- **Over the network (HTTP).** You start Yarr once, and one or more apps connect to its
  address.

### Claude Code, on the same computer

```bash
claude mcp add yarr \
  -e YARR_SERVICES=sonarr,plex \
  -e YARR_SONARR_URL=http://192.168.1.5:8989 \
  -e YARR_SONARR_API_KEY=your-key \
  -e YARR_PLEX_URL=http://192.168.1.5:32400 \
  -e YARR_PLEX_TOKEN=your-token \
  -- npx -y @dinglebear/yarr@3.1.2 mcp
```

Or put it in a project's `.mcp.json`:

```json
{
  "mcpServers": {
    "yarr": {
      "command": "npx",
      "args": ["-y", "@dinglebear/yarr@3.1.2", "mcp"],
      "env": {
        "YARR_SERVICES": "sonarr",
        "YARR_SONARR_URL": "http://192.168.1.5:8989",
        "YARR_SONARR_API_KEY": "${YARR_SONARR_API_KEY}"
      }
    }
  }
}
```

`${YARR_SONARR_API_KEY}` takes the key from your environment, so it doesn't end up in the
file. You can also leave `env` out and keep everything in `~/.yarr/.env`, see
[Settings](#settings).

### Claude Code, over the network

Start Yarr first. This way only apps on the same computer can reach it, so it needs no
password:

```bash
npx -y @dinglebear/yarr serve
```

Then add its address:

```bash
claude mcp add --transport http yarr http://127.0.0.1:40070/mcp
```

If Yarr has a password, send it along:

```bash
claude mcp add --transport http yarr http://127.0.0.1:40070/mcp \
  --header "Authorization: Bearer your-password"
```

To reach Yarr from other computers, first read [Who can use it](#who-can-use-it).

### Codex

```toml
[mcp_servers.yarr]
command = "npx"
args = ["-y", "@dinglebear/yarr@3.1.2", "mcp"]
env = { YARR_SERVICES = "sonarr", YARR_SONARR_URL = "http://192.168.1.5:8989", YARR_SONARR_API_KEY = "your-key" }
```

### Labby

[Labby](https://github.com/dinglebear-ai/labby) puts all your MCP servers behind one address.
Leave `YARR_MCP_TOOL_MODE` as it is, so that Labby can find everything Yarr can do. See
[Choose how your AI app sees Yarr](#choose-how-your-ai-app-sees-yarr).

### Any other MCP app

Let it start `yarr mcp`, or `npx -y @dinglebear/yarr@3.1.2 mcp`, with the same settings.

### Use the plugin

In a Claude Code chat:

```text
/plugin marketplace add dinglebear-ai/yarr
/plugin install yarr@yarr
```

Claude Code then asks for the addresses and keys of your apps. The plugin needs Node.js, and
always starts the version of Yarr it was made for.

There are also 11 small plugins for a single app, such as `sonarr@yarr` and `plex@yarr`. They
don't use Yarr at all: they teach your agent to talk to that app directly.
[The plugin guide](https://github.com/dinglebear-ai/yarr/blob/main/docs/PLUGINS.md) explains both, and covers Codex and Gemini.

### Check the connection by hand

This asks a running server for its tools, the same way an AI app would:

```bash
curl -s -X POST http://127.0.0.1:40070/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

## Add your apps

List the apps in `YARR_SERVICES`, then give each one its address and key. `<NAME>` is the name
from that list in capitals:

```bash
YARR_SERVICES=sonarr,qbittorrent,plex

YARR_SONARR_URL=http://192.168.1.5:8989
YARR_SONARR_API_KEY=your-key

YARR_QBITTORRENT_URL=http://192.168.1.5:8080
YARR_QBITTORRENT_USERNAME=admin
YARR_QBITTORRENT_PASSWORD=your-password

YARR_PLEX_URL=http://192.168.1.5:32400
YARR_PLEX_TOKEN=your-token
```

| App | Name | What it needs | Where to find it |
|---|---|---|---|
| Sonarr | `sonarr` | `_API_KEY` | **Settings > General > Security** |
| Radarr | `radarr` | `_API_KEY` | **Settings > General > Security** |
| Prowlarr | `prowlarr` | `_API_KEY` | **Settings > General > Security** |
| Bazarr | `bazarr` | `_API_KEY` | **Settings > General > Security** |
| Seerr | `seerr` | `_API_KEY` | **Settings > General** |
| Tautulli | `tautulli` | `_API_KEY` | **Settings > Web Interface > API** |
| SABnzbd | `sabnzbd` | `_API_KEY` | **Config > General > Security** |
| qBittorrent | `qbittorrent`, or `qbit` | `_USERNAME` and `_PASSWORD` | What you type to open its web page |
| Plex | `plex` | `_TOKEN` | Open **Get Info > View XML** on any film. The token is in the address |
| Jellyfin | `jellyfin` | `_API_KEY` or `_TOKEN` | **Dashboard > API Keys** |
| Tracearr | `tracearr` | `_API_KEY` or `_TOKEN` | Its settings |
| Audiobookshelf | `audiobookshelf`, or `abs` | `_TOKEN` | A token of your own user |
| Shelfmark | `shelfmark` | `_API_KEY` | `SHELFMARK_API_KEY` of your Shelfmark |
| MeTube | `metube` | nothing, or `_TOKEN` | Only if a proxy in front of it asks for one |
| Silo | `silo` | `_TOKEN` | A Jellyfin-style token from Silo. Its newer API keys don't work here |

Use the plain address, without `/api` at the end. For Silo, use the address where it acts like
Jellyfin.

**Two of the same app?** Give each its own name and say what it is:

```bash
YARR_SERVICES=sonarr,anime
YARR_ANIME_KIND=sonarr
YARR_ANIME_URL=http://192.168.1.5:8990
YARR_ANIME_API_KEY=your-other-key
```

**Coming from Overseerr?** Yarr only works with Seerr, which replaced it. Move your server over
first with [Seerr's guide](https://docs.seerr.dev/migration-guide/), then use the name `seerr`.
To keep the old name, set `YARR_OVERSEERR_KIND=seerr`.

Check everything at once:

```bash
yarr doctor
```

It asks each app for its status, and says what to fix.

## What it can do

Your AI app sees one tool for each thing that Yarr can do. The name of your app comes first: an
app called `sonarr` has `sonarr__service_status` and `sonarr__op__get_series`, for example. Each
tool says what it needs, so you can just ask for what you want.

With a few apps that's hundreds of tools. Yarr sends the list in pages, and your AI app has to ask
for the next page to see them all.

There is also a way with a single tool that runs scripts, called `codemode`. See
[Choose how your AI app sees Yarr](#choose-how-your-ai-app-sees-yarr). The AI app then writes a
short script that can use all of your apps. So one question can look in Radarr, check the
downloads and start a search:

```js
async () => {
  const queue = await radarr.get_queue();
  await radarr.post_command({ body: { name: "MoviesSearch", movieIds: [456] } });
  return { downloading: queue.records?.length };
}
```

The script runs in a small closed box inside Yarr. It can only reach your apps through Yarr. It
can't open files, other websites or a shell.

| App | What you can do with it |
|---|---|
| Sonarr, Radarr, Prowlarr, Seerr, Plex, Jellyfin | Almost everything their own API can do, from 127 things for Prowlarr to 346 for Jellyfin |
| SABnzbd, qBittorrent | See, add, pause, resume and remove downloads. SABnzbd also shows its history |
| MeTube | See and add YouTube downloads, start or cancel one, clear a finished one |
| Shelfmark | Search for books, ask for them, download them and manage the queue. 43 actions, see [the list](https://github.com/dinglebear-ai/yarr/blob/main/docs/SHELFMARK_API.md) |
| Tautulli | See who is watching, the history, users and libraries. Refresh them, and clear the picture cache |
| Bazarr | See which subtitles are there and which are missing |
| Tracearr | See streams, history, users, top titles and broken rules. Stop a stream |
| Audiobookshelf | Look through libraries, search, and see or set how far you are |
| Silo | 12 things, all reading: look around, search, what you're watching |

Plex, Jellyfin, Audiobookshelf and Silo also share a few simple actions that work the same in
each: list the libraries, search, show an item and show how far you are. Jellyfin and
Audiobookshelf can set that too. See [the player guide](https://github.com/dinglebear-ai/yarr/blob/main/docs/PLAYER_ADAPTERS.md).

[The full list](https://github.com/dinglebear-ai/yarr/blob/main/docs/TOOLS_ACTIONS_ENDPOINTS.md) has every action, with what it needs. Inside a
script, `codemode.search("add a series")` finds the right one and
`codemode.describe("sonarr.post_series")` explains it.

A script stops after 30 seconds, and its answer can be about 24,000 characters. It should pick
what it needs, not send back whole libraries.

### Actions that work for every app

Without a setting, your AI app only has `service_status` and the `op` actions from this table. With
`YARR_MCP_TOOL_MODE=flat` it has them all. On the command line you can use them too, under
shorter names such as `yarr sonarr get` and `yarr snippet list`.

| Action | What it does | Permission |
|---|---|---|
| `service_status` | Asks the app for its status | read |
| `api_get` | Reads any address of the app's own API | write |
| `api_post`, `api_put` | Sends something to it | write |
| `api_delete` | Deletes something through it. Asks first | write |
| `op` | Runs one of the many actions of Sonarr, Radarr, Prowlarr, Seerr, Plex, Jellyfin or Silo | write |
| `codemode` | Runs a script | write |
| `snippet_list` | Lists the scripts you saved | read |
| `snippet_save`, `snippet_run`, `snippet_delete` | Saves, runs or deletes one | write |
| `help` | Shows a short guide | none |

Shelfmark, MeTube, Audiobookshelf and Silo only allow a few addresses with the `api_` actions,
because others could restart them or show private settings.

### Choose how your AI app sees Yarr

`YARR_MCP_TOOL_MODE` decides which tools your AI app gets:

| Value | What your AI app sees | Choose it when |
|---|---|---|
| `atomic` | One tool for each thing Yarr can do | You have no reason to change it. This is what you get without the setting |
| `flat` | One tool for each of your apps, such as `sonarr` and `plex` | Your AI app can't handle a long list of tools |
| `codemode` | One tool, `yarr`, that runs scripts | You want one question to use several apps at once |

Restart Yarr after a change, and let your AI app load the list of tools again.

In `atomic`, the answer is there twice: as text, and as data in `structuredContent`. If an app
sent something Yarr didn't expect, the data has `schemaMismatch: true`, and the answer itself is
still there in `payloadJson`.

## Use the command line

You always name the app first, then what you want:

```bash
yarr sonarr status
yarr sonarr op get_series                       # one of the many actions of Sonarr's own API
yarr radarr op post_command --args '{"body":{"name":"MoviesSearch","movieIds":[456]}}'

yarr qbittorrent queue
yarr sabnzbd history --limit 10
yarr metube enqueue --url https://youtu.be/VIDEO_ID --pending
yarr tautulli activity
yarr bazarr wanted-movies
yarr tracearr v2-history --page-size 25 --watched false
yarr shelfmark search --query "A Christmas Carol"
yarr abs in-progress
yarr plex player-search --library-id 1 --query "Dune"

yarr sonarr get --path /api/v3/system/status    # any address of the app's own API
yarr radarr post --path /api/v3/command --body '{"name":"RefreshMovie"}'
yarr radarr delete --path /api/v3/movie/12      # deletes at once, without asking

yarr codemode --code 'async () => sonarr.get_system_status()'
yarr snippet save --name status --code 'async () => sonarr.get_system_status()'
yarr snippet run --name status

yarr serve                   # start the server on port 40070
yarr mcp                     # for an app that starts Yarr itself (stdio)
yarr doctor [--json]         # check your settings and apps
yarr watch --once            # is the server on port 40070 up?
yarr help                    # the actions, as JSON
yarr --help                  # every command
```

## Settings

Yarr reads its settings from environment variables. To keep them in a file, put them in
`~/.yarr/.env`, one `NAME=value` per line. In a container that file is `/data/.env`. A variable
that is already set wins over the file.

| Setting | Default | What it is |
|---|---|---|
| `YARR_SERVICES` | empty | The names of your apps, separated by commas |
| `YARR_<NAME>_URL` | none | The address of that app. Every app in the list needs one |
| `YARR_<NAME>_API_KEY`, `_TOKEN`, `_USERNAME`, `_PASSWORD` | none | How to sign in to it, see [Add your apps](#add-your-apps) |
| `YARR_<NAME>_KIND` | the name | Which app it is, if the name doesn't say so |
| `YARR_HTTP_TIMEOUT_SECS` | `30` | How long to wait for an app, in seconds |
| `YARR_MCP_HOST` | `127.0.0.1` | Where it listens. `127.0.0.1` is only this computer, `0.0.0.0` is every network |
| `YARR_MCP_PORT` | `40070` | The port it listens on |
| `YARR_MCP_TOKEN` | empty | The password apps must send to use Yarr |
| `YARR_MCP_STATIC_TOKEN_SCOPES` | `yarr:read` | What that password allows: `yarr:read` or `yarr:write` |
| `YARR_MCP_TOOL_MODE` | `atomic` | Which tools your AI app sees: `atomic`, `flat` or `codemode` |
| `YARR_MCP_ALLOWED_HOSTS` | empty | The names or addresses other computers use to reach Yarr, separated by commas, such as `192.168.1.5,nas` |
| `YARR_MCP_DISABLE_DELETE_PROMPTS` | `false` | `true` deletes without asking |
| `RUST_LOG` | `info` for the server | How much it writes to its log |

[All settings](https://github.com/dinglebear-ai/yarr/blob/main/docs/CONFIG.md) has the rest, including sign-in with Google and `config.toml`.

## Who can use it

Anyone who can use Yarr can use your media apps with your keys, so decide who that is:

| How you run it | Who gets in |
|---|---|
| `yarr mcp` | The app that started it |
| `yarr serve` | Any program on this computer, without a password |
| `yarr serve` with `YARR_MCP_TOKEN` | Apps that send the header `Authorization: Bearer <password>` |
| `yarr serve` with `YARR_MCP_AUTH_MODE=oauth` | People who sign in with an allowed Google account |

There are 2 permissions. `yarr:read` can look at the status of your apps and use the actions
that only read. `yarr:write` can do everything, and scripts always need it.

A password only gives `yarr:read` at first. Your AI app then still lists every tool, but most of
them answer that they need more. All actions of Sonarr, Radarr, Prowlarr, Seerr, Plex, Jellyfin
and Silo with `op` in their name need `yarr:write`, also those that only look. So do scripts. To
let the password do everything, add `YARR_MCP_STATIC_TOKEN_SCOPES=yarr:write`.

To let other computers in, set all of this:

```bash
YARR_MCP_HOST=0.0.0.0
YARR_MCP_TOKEN=            # a long random one: openssl rand -hex 32
YARR_MCP_STATIC_TOKEN_SCOPES=yarr:write
YARR_MCP_ALLOWED_HOSTS=192.168.1.5
```

Yarr won't start on a network without a password or a sign-in, and it refuses a password that
is easy to guess. [The sign-in guide](https://github.com/dinglebear-ai/yarr/blob/main/docs/AUTH.md) has the steps for Google and for a proxy
that checks people itself.

## Keep it safe

- **Deleting asks first.** When an AI app wants to delete something, Yarr shows you the
  question in that app, also from inside a script. If the app can't show questions, Yarr
  refuses and nothing changes. `YARR_MCP_DISABLE_DELETE_PROMPTS=true` turns this off for
  everyone.
- **Other changes don't ask.** Adding a film, changing a profile or pausing a download happens
  at once. To be sure nothing changes, use a password that only has `yarr:read`, and not
  `codemode`.
- **The command line never asks.** `yarr radarr delete` deletes at once.
- **Removing a download keeps the files,** unless you add `--delete-files`. MeTube is
  different: with `DELETE_FILE_ON_TRASHCAN=true` in MeTube's own settings, clearing a finished
  download deletes its file too.
- **Keys stay with Yarr.** Put them in the settings. Yarr has no tool that asks for them, and
  refuses an address with a key in it.
- **Before you open it to the internet,** use a sign-in and put an `https://` address in front
  of it. The pages `/health`, `/ready`, `/status` and `/metrics` never ask for a password. They
  show no keys, but `/metrics` shows the names of your apps, so let your proxy block them.

## Run it all the time

### With Docker

The image is `ghcr.io/dinglebear-ai/yarr`, for Linux on x64. It runs as user 1000, which must be
able to write to your settings folder.

```bash
mkdir -p ~/.yarr
chmod 700 ~/.yarr
```

Put your settings in `~/.yarr/.env`:

```bash
YARR_SERVICES=sonarr
YARR_SONARR_URL=http://192.168.1.5:8989
YARR_SONARR_API_KEY=your-key
YARR_MCP_HOST=0.0.0.0
YARR_MCP_TOKEN=your-long-random-password
YARR_MCP_STATIC_TOKEN_SCOPES=yarr:write
```

Then start it:

```bash
docker run -d --name yarr --restart unless-stopped \
  -p 127.0.0.1:40070:40070 \
  -v ~/.yarr:/data \
  ghcr.io/dinglebear-ai/yarr:3.1.2
curl -sf http://127.0.0.1:40070/ready
```

Inside a container `127.0.0.1` is the container itself, so use the real address of your apps, or
their container names if they share a Docker network. To let other computers in, leave
`127.0.0.1:` out of the `-p` line and set `YARR_MCP_ALLOWED_HOSTS`.

This repo also has Compose files. `docker-compose.yml` builds the image from your copy of the
code, and `docker-compose.prod.yml` uses the ready-made one. Only this computer can connect. To let
others in, run this first, with your own address:

```bash
export YARR_MCP_BIND_ADDRESS=0.0.0.0 YARR_MCP_ALLOWED_HOSTS=192.168.1.5
```

The files also need a Docker network called `mcp` (`docker network create mcp`), and
`docker-compose.prod.yml` needs `YARR_MCP_IMAGE`, such as `ghcr.io/dinglebear-ai/yarr:3.1.2`.

### On Linux, without Docker

Install Yarr with the script, put your settings in `~/.yarr/.env`, and create
`~/.config/systemd/user/yarr-mcp.service`:

```ini
[Unit]
Description=Yarr
After=network.target

[Service]
ExecStart=%h/.local/bin/yarr serve
Restart=on-failure
RestartSec=5

[Install]
WantedBy=default.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now yarr-mcp
loginctl enable-linger      # keep it running when you sign out
journalctl --user -u yarr-mcp -f
```

### Is it running?

| Address | What it says |
|---|---|
| `/health` | Yarr runs |
| `/ready` | Yarr runs and has at least one app. It doesn't check that the app answers |
| `/status` | The version |
| `/metrics` | Numbers for Prometheus, see [Watch over it](https://github.com/dinglebear-ai/yarr/blob/main/docs/OBSERVABILITY.md) |

`yarr doctor` checks the apps themselves.

### Update it, or go back

With Docker, change the version in the command and start it again. To go back, use the old
version. With the install script, run it again, or with `YARR_VERSION=v3.1.2` for a certain
one. Your settings stay where they are.

## When something goes wrong

Start with `yarr doctor`.

| What you see | Why | What to do |
|---|---|---|
| `Static bearer auth cannot use YARR_MCP_TOOL_MODE=codemode without yarr:write` | You set a password that may only look, and scripts need more | See [Who can use it](#who-can-use-it) |
| `Refusing network exposure with a weak bearer token` | The password is too easy to guess | Make one with `openssl rand -hex 32` |
| `YARR_PLEX_URL is required for service plex` | `plex` is in `YARR_SERVICES`, but has no address | Add the address, or take it out of the list |
| ``service kind `radarr` is not configured`` | `radarr` isn't in `YARR_SERVICES` | Add it, with its address and key |
| `401` from Yarr's own address | The password is missing or wrong | Compare `YARR_MCP_TOKEN` with the header your app sends |
| `forbidden: requires scope: yarr:write` | The password may only look | Set `YARR_MCP_STATIC_TOKEN_SCOPES=yarr:write` |
| `Host header is not allowed` | You use a name or address that Yarr doesn't know | Add it to `YARR_MCP_ALLOWED_HOSTS` |
| An app answers `401` | Its key is wrong or was changed | Copy the key again |
| An app can't be reached | The address is wrong, or Yarr runs in a container and you used `localhost` | Use the real address of the computer |
| `requires an elicitation-capable MCP client` | Your AI app can't show Yarr's question before deleting | Use the command line, or another app |
| `path must not include query-string secrets` | There is a key in the address | Take it out. Yarr adds the key itself |
| A plugin for one app says it isn't configured | Its settings are missing | Fill them in and start a new session |

## How it works

```text
Your AI app          The yarr command
     |                      |
     v                      v
  src/mcp                src/cli
     \                      /
      v                    v
   the list of actions, and who may use them
                 |
                 v
       the actual work (src/app)
                 |
                 v
   your apps, each with its own key (src/yarr)
```

The tools and the commands only read what you ask and show the answer. The work happens in one
place, so both always do the same.

Most actions of Sonarr, Radarr, Prowlarr, Seerr, Plex and Jellyfin aren't written by hand. They
come from the descriptions those apps publish of their own API. What can't work safely is left
out, and [the full list](https://github.com/dinglebear-ai/yarr/blob/main/docs/TOOLS_ACTIONS_ENDPOINTS.md#generated-operations-spec-backed-services)
says why.

Yarr keeps no copy of your media or your lists, and has no schedule and no web page of its own.
In `~/.yarr` it keeps your settings, saved scripts, a log, and files that scripts wrote, which
it deletes after 7 days.

## Work on the code

```bash
just dev                              # start it from the code, for this computer only
just verify                           # formatting, lint and tests
cargo xtask gen-openapi               # after you change a file in specs/
cargo xtask tool-docs                 # after you change an action: renews the full list
python3 scripts/check-doc-links.py    # after you change the docs
node packages/yarr-mcp/scripts/sync-readme.js   # after you change this README
```

[CLAUDE.md](https://github.com/dinglebear-ai/yarr/blob/main/CLAUDE.md) explains how the code is
laid out and how to add an action.

The version in `Cargo.toml`, the npm package, `server.json` and the plugins always changes
together, and the release does that by itself. If a release stops halfway, follow
[this guide](https://github.com/dinglebear-ai/yarr/blob/main/docs/runbooks/partial-release.md).

## Names

| What | Name |
|---|---|
| Repository | `dinglebear-ai/yarr` |
| Command and Rust package | `yarr` |
| npm package | `@dinglebear/yarr` |
| MCP tool | One for each thing Yarr can do, or as `YARR_MCP_TOOL_MODE` says |
| Docker image | `ghcr.io/dinglebear-ai/yarr` |
| MCP registry | `ai.dinglebear/yarr` |
| Settings folder | `~/.yarr`, or `/data` in containers |
| Settings | `YARR_*` and `YARR_MCP_*` |

Yarr used to be called Rustarr. Old `RUSTARR_*` settings still work, and Yarr copies
`~/.rustarr/.env` over the first time it starts.


## Related servers

More MCP servers from Dinglebear:

- [labby](https://github.com/dinglebear-ai/labby): puts all your MCP servers behind one address.
- [rapprise](https://github.com/dinglebear-ai/rapprise): sends notifications through Apprise, to Slack, email, Telegram and many more.
- [rgotify](https://github.com/dinglebear-ai/rgotify): sends push notifications through Gotify.
- [runifi](https://github.com/dinglebear-ai/runifi): looks after a UniFi network.
- [rtailscale](https://github.com/dinglebear-ai/rtailscale): manages the devices, users and keys of a Tailscale network.
- [unraid](https://github.com/dinglebear-ai/unraid): looks after an Unraid server.
- [rarcane](https://github.com/dinglebear-ai/rarcane): manages Docker containers through Arcane.
- [synapse](https://github.com/dinglebear-ai/synapse): looks after Docker and files on several computers over SSH.
- [ytdl-rmcp](https://github.com/dinglebear-ai/rytdl): downloads videos and their details.
- [cortex](https://github.com/dinglebear-ai/cortex): collects and searches the logs of your computers.
- [axon](https://github.com/dinglebear-ai/axon): reads websites and searches what it found.
- [lumen](https://github.com/dinglebear-ai/lumen): searches code by meaning, on your own computer.
- [soma](https://github.com/dinglebear-ai/soma): the base for building servers like these.

## More docs

- [Quickstart](https://github.com/dinglebear-ai/yarr/blob/main/docs/QUICKSTART.md): from nothing to a first answer in your AI app.
- [All settings](https://github.com/dinglebear-ai/yarr/blob/main/docs/CONFIG.md)
- [Who can use it](https://github.com/dinglebear-ai/yarr/blob/main/docs/AUTH.md): passwords, sign-in with Google, and proxies.
- [Everything it can do](https://github.com/dinglebear-ai/yarr/blob/main/docs/TOOLS_ACTIONS_ENDPOINTS.md)
- [Scripts](https://github.com/dinglebear-ai/yarr/blob/main/docs/API.md): what they can use, with examples.
- [Players](https://github.com/dinglebear-ai/yarr/blob/main/docs/PLAYER_ADAPTERS.md): Plex, Jellyfin, Audiobookshelf and Silo in the same way.
- [Plugins](https://github.com/dinglebear-ai/yarr/blob/main/docs/PLUGINS.md)
- [Watch over it](https://github.com/dinglebear-ai/yarr/blob/main/docs/OBSERVABILITY.md): numbers, logs and alerts.
- [All docs](https://github.com/dinglebear-ai/yarr/blob/main/docs/README.md)

## License

The parts written by Dinglebear are licensed under AGPL-3.0-only, see
[LICENSE](https://github.com/dinglebear-ai/yarr/blob/main/LICENSE). If your organization needs
other terms, you can get a separate commercial license. Code from others keeps its own license.
See [LICENSING.md](https://github.com/dinglebear-ai/yarr/blob/main/LICENSING.md).
