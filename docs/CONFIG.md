---
title: "Settings"
created: 2026-05-22
updated: 2027-01-02
---

# Settings

Yarr looks for its settings in this order, and the first one it finds wins:

1. Environment variables.
2. `.env` in your settings folder.
3. `config.toml` in your settings folder.
4. The defaults on this page.

The settings folder is `~/.yarr`, or `/data` in a container. Change it with `YARR_HOME`, or point
to another `config.toml` with `YARR_CONFIG`. From the `.env` file Yarr only reads names that start
with `YARR_` or `RUSTARR_` (its old name), and `RUST_LOG`.

Put keys and passwords in `.env`, and never in a file that others can read or in git. After a
change, start Yarr again.

## Your media apps

`<NAME>` is a name from `YARR_SERVICES` in capitals. Characters that aren't letters or numbers
become `_`, so `my-sonarr` uses `YARR_MY_SONARR_URL`.

| Setting | What it is |
|---|---|
| `YARR_SERVICES` | The names of your apps, separated by commas, such as `sonarr,radarr,plex` |
| `YARR_<NAME>_URL` | The address of the app. Needed for every name in the list |
| `YARR_<NAME>_API_KEY` | Its key |
| `YARR_<NAME>_TOKEN` | Its token, for apps that use one, such as Plex |
| `YARR_<NAME>_USERNAME`, `YARR_<NAME>_PASSWORD` | For qBittorrent |
| `YARR_<NAME>_KIND` | Which app it is, when the name doesn't say so, such as `YARR_ANIME_KIND=sonarr` |
| `YARR_HTTP_TIMEOUT_SECS` | How long to wait for an app, in seconds. Default `30`. Try `90` when Prowlarr is slow to list its indexers |

The kinds are `sonarr`, `radarr`, `prowlarr`, `seerr`, `bazarr`, `tautulli`, `tracearr`,
`sabnzbd`, `qbittorrent`, `plex`, `jellyfin`, `silo`, `shelfmark`, `metube` and
`audiobookshelf`. [This table](../README.md#add-your-apps) says what each one needs.

### Seerr, and moving from Overseerr

Yarr works with Seerr, and no longer with Overseerr. Move in this order:

1. Move your server to Seerr with [its own guide](https://docs.seerr.dev/migration-guide/).
   Make a backup first.
2. Take `overseerr` out of `YARR_SERVICES`, and add `seerr` with its address and key. Or keep the
   name and set `YARR_OVERSEERR_KIND=seerr`.
3. Check it with `yarr seerr status`.

If you have your own scripts, these things changed:

- The details of a season now need `seasonNumber`, not `seasonId`:
  `seerr.get_tv_season_by_season_number_tv_id`.
- Listing Plex libraries no longer takes `sync` or `enable`. Use
  `POST /api/v1/settings/plex/library/sync` or `PUT /api/v1/settings/plex/library/{libraryId}`.
- Settings for LunaSea are gone.

## The server

These are for `yarr serve`. `yarr mcp` only uses `YARR_MCP_TOOL_MODE`,
`YARR_MCP_DISABLE_DELETE_PROMPTS`, `YARR_MCP_SERVER_NAME` and the settings for scripts.

| Setting | Default | What it is |
|---|---|---|
| `YARR_MCP_HOST` | `127.0.0.1` | Where it listens. `127.0.0.1` is only this computer, `0.0.0.0` is every network |
| `YARR_MCP_PORT` | `40070` | The port |
| `YARR_MCP_TOKEN` | empty | The password apps must send. When set, it is always needed, also on this computer |
| `YARR_MCP_STATIC_TOKEN_SCOPES` | `yarr:read` | What that password allows: `yarr:read`, or `yarr:write` for everything |
| `YARR_MCP_TOOL_MODE` | `atomic` | `atomic` gives one tool for each thing Yarr can do. `codemode` gives one tool that runs scripts. `flat` gives one tool for each of your apps, without scripts |
| `YARR_MCP_ALLOWED_HOSTS` | empty | The names or addresses other computers use to reach Yarr, separated by commas. Others are refused |
| `YARR_MCP_ALLOWED_ORIGINS` | empty | Web pages that may use Yarr from a browser, such as `https://claude.ai` |
| `YARR_MCP_DISABLE_DELETE_PROMPTS` | `false` | `true` deletes without asking, for everyone |
| `YARR_NOAUTH` | `false` | `true` leaves the sign-in to a proxy in front of Yarr. See [Who can use it](AUTH.md#let-a-proxy-check) |
| `YARR_MCP_NO_AUTH` | `false` | `true` turns the password off. Only works with `127.0.0.1` |
| `YARR_MCP_SERVER_NAME` | `yarr` | The name apps see |

With a password that only has `yarr:read`, Yarr won't start in the mode `codemode`, because its
one tool would refuse everything. Use `atomic` or `flat`, or give the password `yarr:write`.

## Sign-in with Google

Only needed with `YARR_MCP_AUTH_MODE=oauth`. [Who can use it](AUTH.md#sign-in-with-google) has the
steps.

| Setting | Default | What it is |
|---|---|---|
| `YARR_MCP_AUTH_MODE` | `bearer` | `oauth` turns it on |
| `YARR_MCP_PUBLIC_URL` | none | The `https://` address people use, without anything after the name |
| `YARR_MCP_GOOGLE_CLIENT_ID`, `YARR_MCP_GOOGLE_CLIENT_SECRET` | none | From Google |
| `YARR_MCP_AUTH_ADMIN_EMAIL` | none | The Google accounts that may sign in, separated by commas |
| `YARR_MCP_AUTH_SQLITE_PATH` | `~/.yarr/auth.db`, or `/data/auth.db` in Docker | Where sign-ins are kept. If older files are in `/data`, Yarr keeps using them |
| `YARR_MCP_AUTH_KEY_PATH` | `auth-jwt.pem` in the same folder | The key that signs them |
| `YARR_MCP_TOKEN_ENCRYPTION_KEY` | made for you | Locks the saved sign-ins. If you leave it out, Yarr makes one and keeps it in `auth-token-encryption.key` beside the other key |
| `YARR_MCP_AUTH_ACCESS_TOKEN_TTL_SECS` | `3600` | How long a sign-in works before the app renews it |
| `YARR_MCP_AUTH_REFRESH_TOKEN_TTL_SECS` | `2592000` | How long an app can renew it: 30 days |
| `YARR_MCP_AUTH_CODE_TTL_SECS` | `300` | How long you have to finish signing in |
| `YARR_MCP_AUTH_REGISTER_RPM` | `20` | How many apps one address may register in a minute |
| `YARR_MCP_AUTH_AUTHORIZE_RPM` | `60` | How many sign-ins one address may start in a minute |
| `YARR_MCP_AUTH_ALLOWED_CLIENT_REDIRECT_URIS` | empty | Extra return addresses for apps |

To turn the password off while sign-in is on, set `disable_static_token_with_oauth = true` under
`[mcp.auth]` in `config.toml`. There is no variable for that one.

## Scripts

| Setting | Default | What it is |
|---|---|---|
| `YARR_MCP_CODEMODE_MAX_CONCURRENT` | `4` | How many scripts can run at once |
| `YARR_MCP_CODEMODE_QUEUE_TIMEOUT_MS` | `500` | How long another one waits for its turn, in milliseconds |
| `YARR_MCP_CODEMODE_TIMEOUT_SECS` | `30` | How long a script may run |
| `YARR_CODEMODE_TEI_URL` | empty | A [Text Embeddings Inference](https://github.com/huggingface/text-embeddings-inference) server, which helps `codemode.search` find actions by meaning. If it doesn't answer, search works on words alone |

## Logs

| Setting | Default | What it is |
|---|---|---|
| `RUST_LOG` | `info` for `yarr serve`, `warn` for the rest | How much to write. `debug` shows more |
| `NO_COLOR` | empty | Any value turns colors off |
| `FORCE_COLOR` | empty | Any value keeps colors on, also in a file |

## Docker Compose

Only for the Compose files in this repo. Set these in your shell. `YARR_MCP_HOST`,
`YARR_MCP_ALLOWED_HOSTS` and `YARR_MCP_ALLOWED_ORIGINS` in `~/.yarr/.env` don't count here.

| Setting | Default | What it is |
|---|---|---|
| `YARR_MCP_IMAGE` | none | The image for `docker-compose.prod.yml`, such as `ghcr.io/dinglebear-ai/yarr:3.1.2` |
| `YARR_ENV_FILE` | `~/.yarr/.env` | Your settings file |
| `YARR_MCP_BIND_ADDRESS` | `127.0.0.1` | Who can connect: only this computer. `0.0.0.0` lets others in too |
| `YARR_MCP_ALLOWED_HOSTS`, `YARR_MCP_ALLOWED_ORIGINS` | our own names, and this computer | The names other computers use to reach Yarr |
| `YARR_MCP_HOST_PORT` | `40070` | The port on your computer |
| `DOCKER_NETWORK` | `mcp` | The Docker network. It must already exist |

## config.toml

Settings that aren't secret can also be in a `config.toml`.
[config.example.toml](../config.example.toml) explains each field. Yarr doesn't start when `[mcp]`
or `[mcp.auth]` has a field it doesn't know, so you notice a typing mistake.
