---
title: "Go back to the old version"
created: 2026-07-16
updated: 2027-01-02
---

# Go back to the old version

Use this page to update a Yarr that others rely on, or when an update broke something. The commands
are for `docker-compose.prod.yml`. Without Docker, run the install script with the version you want,
such as `YARR_VERSION=v3.1.2`.

Your settings and saved scripts are in `~/.yarr` and stay there.

## Before you update

Write down which image runs now:

```bash
docker inspect --format '{{.Config.Image}}' yarr | tee .yarr-previous-image
```

Choose the new one. `latest` changes over time, so use a version, or the fixed address that starts
with `sha256:`. Then check your settings with it:

```bash
export YARR_MCP_IMAGE='ghcr.io/dinglebear-ai/yarr:3.1.2'
docker compose -f docker-compose.prod.yml config --quiet
docker compose -f docker-compose.prod.yml run --rm --no-deps yarr-mcp doctor --json
```

`yarr-mcp` is the name in the Compose file. The container is called `yarr`.

## Update

```bash
docker compose -f docker-compose.prod.yml up -d --wait --force-recreate yarr-mcp
curl -f http://127.0.0.1:40070/ready
```

If you changed the addresses under `ports`, use one of those in place of `127.0.0.1`. Then ask for
the status of one of your media apps from your AI app.

## Go back

```bash
export YARR_MCP_IMAGE="$(cat .yarr-previous-image)"
docker compose -f docker-compose.prod.yml up -d --wait --force-recreate yarr-mcp
curl -f http://127.0.0.1:40070/ready
```

If you report the problem, add the image that failed, and what `docker logs yarr` and `yarr doctor`
said. Leave out keys.
