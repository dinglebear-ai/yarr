---
title: "Nobody gets in"
created: 2026-07-16
updated: 2027-01-02
---

# Nobody gets in

Use this page when apps get `401`, `403` or `429` from Yarr, when signing in fails, or when nobody
can delete anything.

If `401` comes from Sonarr or another media app, see
[A media app doesn't answer](upstream-failures.md).

## Find out what is wrong

1. Run `yarr doctor --json` with the same settings as the server. It doesn't show your keys.
2. Open `/ready`. If that works, Yarr runs, and the problem is only who gets in.
3. Look at what the app gets back:

| What you see | Why | What to do |
|---|---|---|
| `401`, `missing bearer token` | The app sends no password | Add the header `Authorization: Bearer <password>` in the app |
| `401` with a password | The password is wrong, or turned off | Compare it with `YARR_MCP_TOKEN`. With `disable_static_token_with_oauth = true` no password works |
| `requires scope: yarr:write` | It may only look | Set `YARR_MCP_STATIC_TOKEN_SCOPES=yarr:write`. With Google, sign in again and allow changes |
| `Host header is not allowed` | The app uses a name that Yarr doesn't know | Add that name to `YARR_MCP_ALLOWED_HOSTS` |
| Google says the return address is wrong | The address isn't registered | Register your `YARR_MCP_PUBLIC_URL` followed by `/auth/google/callback` at Google |
| `429` when signing in | Too many sign-in requests from one address in a minute. Behind a proxy, everyone shares its address | Wait a minute. Look in your proxy's log for who sends them |
| `OAuth local state is already owned by another yarr replica` | Another Yarr uses the same `auth.db` | Stop that one. Don't delete the `.instance.lock` file while it runs |
| `requires an elicitation-capable MCP client` | The app can't show the question before deleting | Use the command line or another app |
| You said no to the question | Yarr did what you asked | Nothing |

`YARR_MCP_PUBLIC_URL` must be exactly the `https://` address people use, with nothing after the
name.

## Repair it

- Change the setting, and start Yarr again.
- If someone else may have your password, make a new one with `openssl rand -hex 32`, and update
  every app.
- Don't turn off the question before deleting just to get going again.

Then list the tools from an app, and ask for the status of one media app.

## Ask for help

Share the version, how people sign in, the code they got and the time. Leave out passwords, codes
from the sign-in page, cookies and keys.
