---
title: "MCP registry"
created: 2026-05-22
updated: 2027-01-02
---

# MCP registry

The [MCP registry](https://modelcontextprotocol.io/registry/quickstart) is a public list of MCP
servers. Yarr is in it as `ai.dinglebear/yarr`. The entry comes from `server.json` in the main
folder of this repo, and points to the npm package `@dinglebear/yarr`.

## It happens by itself

When a release is published, `mcp-registry.yml` sends `server.json` to the registry. It proves that
we own `dinglebear.ai` with a key that belongs to a DNS record of that domain. Don't change the
version in `server.json` by hand: release-please does that.

If only this step failed, run it again with the tag of the release. Don't use `main` as `ref` here,
because it may have moved on:

```bash
gh workflow run mcp-registry.yml --repo dinglebear-ai/yarr --ref main \
  -f ref=vX.Y.Z -f expected-version=vX.Y.Z
```

Then check that the GitHub release, the npm package and the registry show the same version.

## Change the entry

- `description` must be the same text as in `Cargo.toml`, in the npm package and in the first
  paragraph of the README.
- `packages` names the npm package and the settings people need. Mark secrets with
  `"isSecret": true`.
- The npm package must have `"mcpName": "ai.dinglebear/yarr"`, or the registry refuses it.
