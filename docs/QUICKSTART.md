---
title: "Get started"
created: 2026-05-22
updated: 2027-01-02
---

# Get started

At the end of this page your AI app can look things up in Sonarr. Other apps work the same way.
It takes about 5 minutes.

You need:

- a running Sonarr, and its address, such as `http://192.168.1.5:8989`
- its key, from **Settings > General > Security**
- [Node.js](https://nodejs.org). Without it, use the install script from
  [the README](../README.md#install-it), and type `yarr` where you see
  `npx -y @dinglebear/yarr` below

## 1. Save your settings

```bash
mkdir -p ~/.yarr
chmod 700 ~/.yarr
cat > ~/.yarr/.env <<'EOF'
YARR_SERVICES=sonarr
YARR_SONARR_URL=http://192.168.1.5:8989
YARR_SONARR_API_KEY=your-key
EOF
chmod 600 ~/.yarr/.env
```

Yarr reads this file each time it starts. Put your own address and key in it.

## 2. Check that it works

```bash
npx -y @dinglebear/yarr sonarr status
```

You see Sonarr's version and a few details. If not:

| What you see | What to do |
|---|---|
| `401` | Copy the key again |
| It can't connect | Check the address. Use the computer's address, without `/api` at the end |
| ``service kind `sonarr` is not configured`` | Check that `YARR_SERVICES` has `sonarr` in it |

`npx -y @dinglebear/yarr doctor` checks all your settings and apps.

## 3. Connect your AI app

For Claude Code:

```bash
claude mcp add yarr -- npx -y @dinglebear/yarr@3.1.2 mcp
```

For Codex, in `~/.codex/config.toml`:

```toml
[mcp_servers.yarr]
command = "npx"
args = ["-y", "@dinglebear/yarr@3.1.2", "mcp"]
```

The number keeps your app on one version until you change it. Another app needs the same
two things: the command `npx`, and after it `-y @dinglebear/yarr@3.1.2 mcp`.

Restart the app, and ask "which version of Sonarr do I have?".

## 4. Add your other apps

Add their names to `YARR_SERVICES`, and an address and a key for each:

```bash
YARR_SERVICES=sonarr,radarr,plex
YARR_RADARR_URL=http://192.168.1.5:7878
YARR_RADARR_API_KEY=your-key
YARR_PLEX_URL=http://192.168.1.5:32400
YARR_PLEX_TOKEN=your-token
```

[This table](../README.md#add-your-apps) says what each app needs and where to find it.

## Share one Yarr between several apps

So far, each AI app starts its own Yarr. To run one that they all use, start it yourself:

```bash
npx -y @dinglebear/yarr serve
```

In another window, check it:

```bash
curl -f http://127.0.0.1:40070/ready
```

Then connect to its address:

```bash
claude mcp add --transport http yarr http://127.0.0.1:40070/mcp
```

Only programs on this computer can reach it now. Before you open it to other computers, read
[Who can use it](AUTH.md). To keep it running, see
[Run it all the time](../README.md#run-it-all-the-time).

## Next

- [What it can do](../README.md#what-it-can-do)
- [Keep it safe](../README.md#keep-it-safe)
- [All settings](CONFIG.md)
