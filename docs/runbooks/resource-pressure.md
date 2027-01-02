---
title: "Out of memory or disk space"
created: 2026-07-16
updated: 2027-01-02
---

# Out of memory or disk space

Use this page when Yarr stops by itself, when scripts can't save files, or when an alert about
scripts, files or lost log lines goes off.

## Find out what is wrong

1. With Docker, see whether it ran out of memory. Do this before you start it again:

   ```bash
   docker inspect --format '{{.State.OOMKilled}} {{.RestartCount}} {{.Config.Image}}' yarr
   ```

2. See how much space is left where your settings folder is: `df -h ~/.yarr`.
3. See what takes the space:

   ```bash
   du -sh ~/.yarr/logs ~/.yarr/codemode/*
   ```

| Folder in your settings folder | What is in it | How big it gets |
|---|---|---|
| `logs/` | The log | 4 files of 10 MiB |
| `codemode/artifacts/` | Files that scripts saved | 1 GiB. Yarr deletes them after 7 days |
| `codemode/snippets/` | Your saved scripts | Small |

Yarr also stops saving files when less than 64 MiB is free on the disk.

4. If you use Prometheus, look at `yarr_codemode_active`, `yarr_codemode_runs_total` and
   `yarr_artifact_bytes_total`.

## Repair it

- **Too little disk space.** Delete old files in `codemode/artifacts/`. Keep `codemode/snippets/`:
  those are scripts that someone saved on purpose.
- **Too little memory.** Let fewer scripts run at once with `YARR_MCP_CODEMODE_MAX_CONCURRENT`. Each
  one can use 64 MiB. The Compose files allow 2 GB for the whole container.
- **It started after an update.** [Go back to the old version](deployment-rollback.md).
- **Lost log lines.** `yarr_log_events_dropped_total` goes up when Yarr writes more than the disk can
  keep up with. Use a quieter `RUST_LOG`, and check the disk. With `writer_disconnected` the file
  can't be written at all. A missing line doesn't mean that the request went well.

Then open `/ready`, run a small script, and list your saved scripts with `yarr snippet list`.
