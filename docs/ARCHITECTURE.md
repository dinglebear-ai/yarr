---
title: "Where things are"
created: 2026-05-22
updated: 2027-01-02
---

# Where things are

Yarr is one program. You can use it as a command, as an MCP server that an app starts itself
(stdio), or as an MCP server on the network (HTTP). It has no web page and no other API.

## What happens with a request

```text
a command, or a request from an app      src/cli, src/mcp
        |
the list of actions: does it exist,      src/actions
what does it need, who may use it
        |
the actual work                          src/app
        |
the request, with the app's key          src/yarr
        |
Sonarr, Plex, ...
```

The command line and the MCP side only read what you ask and show the answer. Decisions belong in
`src/app`, checks on input in `src/actions`, and everything about talking to a media app in
`src/yarr`.

## The files

| Files | What is in them |
|---|---|
| `src/config.rs`, `src/config/` | Settings, their defaults, and the list of your apps |
| `src/config/services.rs`, `src/capability.rs` | The 15 kinds of apps: what each can do, how to sign in, and which addresses are allowed |
| `src/actions/registry.rs`, `src/actions/commands/` | Every action, with its description, permission and input |
| `src/actions/dispatch.rs` | Sends an action to the right code |
| `src/app.rs`, `src/app/` | The work itself, with a file for downloads, statistics, subtitles and so on |
| `src/app/openapi_ops.rs` | Runs the actions that come from an app's own API description |
| `src/openapi/generated/` | Those actions, made from `specs/`. Never change them by hand |
| `src/yarr.rs`, `src/yarr/` | Sends the requests, signs in, and limits how long an answer may be |
| `src/mcp.rs`, `src/mcp/` | The tools, the permissions, and the question before deleting |
| `src/server.rs`, `src/server/` | The web server: who gets in, `/health`, `/metrics` and so on |
| `src/codemode.rs`, `src/codemode/` | Runs scripts in a closed box, with the QuickJS engine |
| `src/cli.rs`, `src/cli/` | The commands, and `doctor`, `setup` and `watch` |
| `src/models/` | The shape of answers from apps without an API description |
| `src/logging.rs`, `src/logging/` | The log |

Tests for `src/foo.rs` are in `src/foo_tests.rs`.

## Two kinds of actions

- **Made from a description.** Sonarr, Radarr, Prowlarr, Seerr, Plex, Jellyfin and Silo. The
  descriptions are in `specs/`, and `cargo xtask gen-openapi` turns them into actions. One function
  runs them all.
- **Written by hand.** SABnzbd, qBittorrent, Tautulli, Bazarr, Tracearr, Shelfmark, MeTube and
  Audiobookshelf, and the shared actions for players.

Every app also has `service_status` and the `api_` actions.

## Web addresses

Yarr listens on port 40070:

| Address | Needs a password |
|---|---|
| `POST /mcp` | Yes, if you set one |
| `GET /health`, `/ready`, `/status`, `/metrics` | No |
| `/mcp/.well-known/...` and the sign-in pages | No. Only there with Google sign-in |

## Rules to keep

- Before something is deleted, Yarr asks, also inside a script. If the app can't ask, Yarr refuses.
- After you change an action, run `cargo xtask tool-docs`, and read its difference.
- More rules are in [Rules for the code](PATTERNS.md). [CLAUDE.md](../CLAUDE.md) explains step by step
  how to add an action.
