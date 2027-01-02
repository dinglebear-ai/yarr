---
title: "Watch over it"
created: 2026-05-22
updated: 2027-01-02
---

# Watch over it

## Is it running?

| Address | What it says |
|---|---|
| `GET /health` | `200` when Yarr runs |
| `GET /ready` | `200` when Yarr runs, has at least one app, and sign-in is ready if you use it. Otherwise `503` |
| `GET /status` | The version, and how apps connect |
| `GET /metrics` | Numbers for [Prometheus](https://prometheus.io) |

These never ask for a password, and none of them checks whether your media apps answer. This does:

```bash
yarr doctor --json
```

`yarr watch` keeps an eye on `/health` and writes a line each time something changes. With `--once`
it looks once, and fails if Yarr isn't well.

## Numbers

```bash
curl -f http://127.0.0.1:40070/metrics
```

Besides the usual numbers about web requests, Yarr counts:

| Name | Labels | What it counts |
|---|---|---|
| `yarr_upstream_requests_total` | `service`, `kind`, `outcome` | Requests to your apps: `success`, `transport_error` (no answer), `http_error`, or `oversized` (the answer was too long) |
| `yarr_codemode_runs_total` | `outcome` | Scripts that `started`, `completed` or `failed` |
| `yarr_codemode_active` | none | Scripts that run right now |
| `yarr_auth_failures_total` | `reason` | Refused requests: `missing_http_context`, `missing_auth_context` or `insufficient_scope` (not enough permission) |
| `yarr_auth_token_issuance_total` | `outcome` | Sign-in requests that were `admitted` or `rate_limited` (too many) |
| `yarr_qbittorrent_relogins_total` | `service`, `outcome` | How often Yarr signed in to qBittorrent again: `success` or `failed` |
| `yarr_artifact_bytes_total` | `outcome` | Bytes that scripts saved: `written` or `error` |
| `yarr_snippet_operations_total` | `operation`, `outcome` | `list`, `save`, `run` or `delete` of saved scripts: `success` or `error` |
| `yarr_log_events_dropped_total` | `reason` | Log lines that got lost: `queue_full` or `writer_disconnected` |

[config/prometheus/yarr-alerts.yml](../config/prometheus/yarr-alerts.yml) has ready-made alerts.
Each one names the page that helps. Two things to know:

- The alert for "not ready" needs a job called `yarr-ready`, which checks `/ready` from outside.
- The alert for busy scripts assumes 4 at once. Change it if you changed
  `YARR_MCP_CODEMODE_MAX_CONCURRENT`.

## Logs

`yarr serve` writes its log to the screen, and as JSON to `logs/yarr.log` in your settings folder.
When that file reaches 10 MiB, Yarr starts a new one and keeps the last 3. `yarr mcp` and the other
commands only write warnings, to the screen.

`RUST_LOG=debug` shows more. Keys and passwords are left out.

With Docker, use `docker logs yarr`. With systemd, use `journalctl --user -u yarr-mcp`.

## When something is wrong

- [Nobody gets in](runbooks/authentication-failures.md)
- [A media app doesn't answer](runbooks/upstream-failures.md)
- [Out of memory or disk space](runbooks/resource-pressure.md)
- [Go back to the old version](runbooks/deployment-rollback.md)

## For people who work on the code

Labels must come from a short, fixed list. Never put an address with an id in it, a name that
someone typed, an email address, a file name, the name of a saved script or the text of an error in
a label.

When a weekly check, a Docker build or a release fails, GitHub opens an issue in this repo, or adds
to the one that is open.
