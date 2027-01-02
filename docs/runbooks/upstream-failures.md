---
title: "A media app doesn't answer"
created: 2026-07-16
updated: 2027-01-02
---

# A media app doesn't answer

Use this page when Yarr runs, but Sonarr, qBittorrent or another app fails.

## Find out what is wrong

1. Run this in the same place as the server. In Docker that is
   `docker exec yarr yarr doctor --json`.

   ```bash
   yarr doctor --json
   ```

   It asks each app for its status.
2. Open the app's own web page. If that doesn't work either, the problem isn't Yarr.
3. Look at the error:

| What you see | Why | What to do |
|---|---|---|
| It can't connect | The address is wrong, or Yarr can't reach it from where it runs | In a container, `localhost` is the container itself. Use the computer's address |
| `401` or `403` | The key is wrong or was changed | Copy the key again. For qBittorrent, check `YARR_<NAME>_USERNAME` and `YARR_<NAME>_PASSWORD` |
| It takes too long | The app is slow | See how long its own page takes. Then raise `YARR_HTTP_TIMEOUT_SECS`, which is 30 |
| An error about a certificate | The `https://` address has a certificate that Yarr doesn't trust | Use the `http://` address inside your own network, or a proper certificate |

### qBittorrent

Yarr signs in to qBittorrent and keeps that sign-in. When qBittorrent refuses it, Yarr signs in once
more and tries again. If that keeps failing, the name or password is wrong, or qBittorrent has
banned Yarr's address after too many tries. Look in qBittorrent under
**Tools > Options > Web UI**.

## Repair it

Repair the app or its key first. Starting Yarr again only helps after you changed its settings.

Then check, in this order: `yarr doctor`, `yarr <app> status`, and the thing that failed.

## Ask for help

Share the version, which app it is, the error and the time. Leave out keys, and addresses with a key
in them.
