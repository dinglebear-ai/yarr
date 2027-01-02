---
title: "Yarr docs"
created: 2026-05-22
updated: 2027-01-02
---

# Yarr docs

Yarr lets your AI app run your media apps. New here? Read the [main README](../README.md)
first, then [Get started](QUICKSTART.md).

| Page | What it helps you with |
|---|---|
| [Get started](QUICKSTART.md) | Get Yarr running, step by step |
| [Settings](CONFIG.md) | Every setting and its default |
| [Who can use it](AUTH.md) | Passwords, sign-in with Google, and proxies |
| [Scripts](API.md) | What a script can use, with examples |
| [Everything it can do](TOOLS_ACTIONS_ENDPOINTS.md) | Every action of every app. Made from the code |
| [Players](PLAYER_ADAPTERS.md) | Use Plex, Jellyfin, Audiobookshelf and Silo in the same way |
| [Shelfmark](SHELFMARK_API.md) | What you can do with Shelfmark, and what not |
| [Plugins](PLUGINS.md) | Use Yarr as a plugin in Claude Code, Codex or Gemini |
| [Watch over it](OBSERVABILITY.md) | Is it running? Numbers, logs and alerts |

When something is wrong:

| Page | Use it when |
|---|---|
| [Nobody gets in](runbooks/authentication-failures.md) | Apps get `401`, `403` or `429`, or can't delete |
| [A media app doesn't answer](runbooks/upstream-failures.md) | Yarr runs, but Sonarr or another app fails |
| [Out of memory or disk space](runbooks/resource-pressure.md) | Yarr stops, or can't save files |
| [Go back to the old version](runbooks/deployment-rollback.md) | An update broke something |

For people who work on the code:

| Page | What it helps you with |
|---|---|
| [Where things are](ARCHITECTURE.md) | Which file holds what |
| [Rules for the code](PATTERNS.md) | What `cargo xtask patterns` checks, and why |
| [Rust](RUST.md) | Set up your computer to build the code |
| [Tests](TESTING.md) | Run the tests, and try the tools against real apps |
| [Checks and releases](CI.md) | What GitHub runs, and how a release is made |
| [A release that stopped halfway](runbooks/partial-release.md) | Find out what is missing, and finish it |
| [A library with a security problem](runbooks/dependency-response.md) | What to do when that check fails |
| [MCP registry](MCP-REGISTRY-PUBLISH-GUIDE.md) | How Yarr gets into the public list of MCP servers |
| [Tool contract](MCP_SCHEMA.md) | Made from the code: the basic actions and their permission |
| [Tested addresses](LIVE_ENDPOINT_COVERAGE.md) | Made by the live tests: what was tried against real apps |
| [Scripts for the repo](../scripts/README.md), [xtask](../xtask/README.md) | Small programs that help with the repo |
| [API descriptions](../specs/README.md) | Where the actions of Sonarr, Plex and others come from |

If a page and the code disagree, the code is right.

`sessions/` and `superpowers/` hold old notes and plans. `references/`, if you have it, holds
copies of other projects' docs, which `scripts/refresh-docs.sh` downloads. Don't use any of them
as instructions.
