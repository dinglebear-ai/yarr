---
title: "Who can use it"
created: 2026-05-22
updated: 2027-01-02
---

# Who can use it

Anyone who can use Yarr can use your media apps with your keys. Pick the way that fits:

| Your situation | Use |
|---|---|
| One AI app, on your own computer | `yarr mcp`. The app starts Yarr itself, and nothing else can reach it |
| Several apps on your own computer | `yarr serve`. Without a password, only programs on this computer get in |
| Other computers, and you trust everyone with the password | [A password](#use-a-password) |
| Several people | [Sign-in with Google](#sign-in-with-google) |
| A proxy or [Labby](https://github.com/dinglebear-ai/labby) already checks people | [Let that do it](#let-a-proxy-check) |

Yarr doesn't start on a network without one of the last three.

## What people may do

| Permission | What it allows |
|---|---|
| `yarr:read` | See the status of your apps, and use the actions that only read |
| `yarr:write` | Everything, also scripts and the `api_` actions |

Scripts need `yarr:write`, even one that only reads. Nobody can know beforehand what a script does.
So for people or apps that may only look, don't use `YARR_MCP_TOOL_MODE=codemode`.

All actions that come from an app's own API description need `yarr:write` too, also those that only
look. In the list of tools they have `op` in their name, such as `sonarr__op__get_series`.

`yarr:write` doesn't skip the question before something is deleted. Only
`YARR_MCP_DISABLE_DELETE_PROMPTS=true` does, for everyone at once.

Without a password or sign-in, everyone who gets in may do everything.

## Use a password

Make a long random one. Yarr refuses one that is easy to guess when other computers can reach it.

```bash
openssl rand -hex 32
```

Put it in `~/.yarr/.env`, and choose what it allows:

```bash
YARR_MCP_HOST=0.0.0.0
YARR_MCP_TOKEN=your-long-random-password
YARR_MCP_STATIC_TOKEN_SCOPES=yarr:write
YARR_MCP_ALLOWED_HOSTS=192.168.1.5
```

For a password that may only look, leave out the third line. With `YARR_MCP_TOOL_MODE=codemode`
Yarr then stops at once and says so, because scripts need `yarr:write`.

In `YARR_MCP_ALLOWED_HOSTS`, put the name or address that other computers use to reach Yarr,
without `http://`. With any other name they get `Host header is not allowed`.

Apps send the password in a header:

```text
Authorization: Bearer your-long-random-password
```

To change the password, change it in the file, start Yarr again and update your apps.

## Sign-in with Google

People sign in with their own Google account, so nobody shares a password.

1. Give Yarr an `https://` address through a reverse proxy, such as `https://yarr.example.com`.
2. Create an OAuth client at Google, of the type "Web application". Register exactly the return
   address that Yarr uses: your address followed by `/auth/google/callback`.
3. Put this in `~/.yarr/.env`:

   ```bash
   YARR_MCP_AUTH_MODE=oauth
   YARR_MCP_PUBLIC_URL=https://yarr.example.com
   YARR_MCP_ALLOWED_HOSTS=yarr.example.com
   YARR_MCP_GOOGLE_CLIENT_ID=...
   YARR_MCP_GOOGLE_CLIENT_SECRET=...
   YARR_MCP_AUTH_ADMIN_EMAIL=you@example.com
   ```

   If the proxy runs on another computer or in Docker, also set `YARR_MCP_HOST=0.0.0.0`.
4. Start `yarr serve`, and connect one app before you rely on it. The address for your app is
   your public address followed by `/mcp`.

Good to know:

- **Who gets in.** The Google accounts in `YARR_MCP_AUTH_ADMIN_EMAIL`. For more than one, put
  commas between them. `YARR_MCP_AUTH_ALLOWED_EMAILS` does nothing in this version.
- **What they may do.** An app gets `yarr:read` unless it asks for `yarr:write` when you sign in.
- **The password still works** next to sign-in, if `YARR_MCP_TOKEN` is set. Yarr doesn't refuse
  one that is easy to guess while sign-in is on, so use a long random one or
  [turn it off](CONFIG.md#sign-in-with-google).
- **Back up 3 files:** `auth.db`, `auth-jwt.pem` and `auth-token-encryption.key`, which Yarr makes
  beside it. Without them everyone has to sign in again.
- **Run only one Yarr** with the same `auth.db`. A second one refuses to start. Keep the file on
  the computer itself, not on a network share.
- **Too many tries.** In a minute, one address can register 20 apps, start 60 sign-ins and ask for
  120 access tokens. After that it gets `429`. Behind a proxy, everyone shares the proxy's address,
  so let the proxy limit each visitor. [Settings](CONFIG.md#sign-in-with-google) has the
  first two numbers.

Apps find the sign-in pages by themselves, at the standard addresses and also under `/mcp`:

```text
/mcp/.well-known/oauth-authorization-server
/mcp/.well-known/openid-configuration
/mcp/.well-known/oauth-protected-resource
```

## Let a proxy check

If a proxy or Labby already decides who gets in, Yarr can leave it to that:

```bash
YARR_MCP_HOST=0.0.0.0
YARR_NOAUTH=true
YARR_MCP_ALLOWED_HOSTS=yarr.example.com
```

Yarr then lets in everyone who reaches it, and they may do everything. So make sure that only the
proxy can reach it, with a firewall or a Docker network. Yarr needs the last line here, and
doesn't start without it.

## Always open

`/health`, `/ready`, `/status` and `/metrics` never ask for a password, so that Docker and
monitoring can use them. They show no keys. `/metrics` does show the names of your apps and how
often they are used, so block these addresses in your proxy when Yarr is on the internet.

## While you work on the code

`just dev` starts Yarr without a password, for this computer only. It sets
`YARR_MCP_NO_AUTH=true`, which Yarr only accepts together with `127.0.0.1`.
