---
title: "Web surfaces"
created: 2026-05-22
updated: 2026-07-30
---

---
title: "Web Surfaces"
doc_type: "guide"
status: "active"
owner: "yarr"
audience: ["operators", "contributors", "agents"]
scope: "project"
source_of_truth: false
upstream_refs:
  - "src/server/routes.rs"
last_reviewed: "2026-07-27"
---

# Web surfaces

Yarr does not ship a general standalone web application. The former Next.js
`apps/web/` tree, Rust asset-embedding module, and static-export recipes were
removed. The current web-facing surface is the Streamable HTTP server.

## Core HTTP surface

`yarr serve` exposes:

| Route | Purpose | Authentication |
|---|---|---|
| `/mcp` | Streamable HTTP MCP transport | Bearer, OAuth, or trusted-gateway policy |
| `/health` | Process liveness | Public |
| `/ready` | Configured-service readiness | Public |
| `/status` | Redacted runtime identity | Public |
| `/metrics` | Prometheus metrics | Public |

The probe routes are intentionally bounded and unauthenticated. Restrict them
with host firewall, container publishing, or reverse-proxy policy when the
server is reachable beyond loopback. See [AUTH.md](AUTH.md),
[OBSERVABILITY.md](OBSERVABILITY.md), and [DEPLOYMENT.md](DEPLOYMENT.md).

## Historical note

Historical plans or sessions may still mention a general web UI. Those records
are not current runtime authority. New general-purpose UI work requires an
explicit product/design change; it must not be inferred from the public HTTP
endpoints.
