# SABnzbd

With this skill, your AI app can see, add, pause and remove downloads in SABnzbd, and try failed
ones again.

## Set it up

1. Copy the API key from **Config > General > Security** in SABnzbd.
2. Enter it in the settings of the plugin, with the address of SABnzbd. The plugin writes both to
   `~/.config/lab-sabnzbd/config.json`.
3. Start a new session and ask a question, or try it in a terminal, in the folder of this skill:

   ```bash
   ./scripts/sab-api.sh queue --limit 10
   ```

## What it can do

Your AI app runs these for you. Each goes after `./scripts/sab-api.sh`.

| Command | What it does |
|---|---|
| `queue [--limit N] [--category C] [--search S]` | Shows what is waiting |
| `history [--limit N] [--failed]` | Shows what is done |
| `add <address> [--category C] [--priority P]` | Adds a download by its address |
| `add-file <file> [--category C]` | Adds an NZB file |
| `pause`, `resume` | Pauses or continues everything |
| `pause-job <id>`, `resume-job <id>` | Pauses or continues one download |
| `delete <id> [--files]` | Removes one from the queue |
| `purge [--search S] [--files]` | Empties the queue |
| `delete-history <id\|all> [--files]` | Removes from the history |
| `retry <id>`, `retry-all` | Tries failed downloads again |
| `speedlimit <number>` | Sets the speed, such as `5M`. `0` means no limit |
| `change-category`, `change-priority`, `change-script`, `rename` | Changes one download. Give its id and the new value |
| `categories`, `scripts`, `server-stats`, `warnings`, `status`, `version` | Shows more about SABnzbd |

- With `--files`, the files that were already downloaded are deleted too.
- Priorities are `2` (now), `1` (high), `0` (normal), `-1` (low) and `-2` (paused).

## When something is wrong

| What you see | What to do |
|---|---|
| `plugin config not found` or `set it in the plugin settings` | Enter the settings, and start a new session |
| It can't connect | Open the address in a browser. In a container, `localhost` is the container itself |
| `401` or `403` | The API key isn't right. Copy it again |
