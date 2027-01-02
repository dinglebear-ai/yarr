# Jellyfin

With this skill, your AI app can see what plays on Jellyfin, search it, and see its users and
libraries.

## Set it up

1. Copy the API key from **Dashboard > API Keys** in Jellyfin.
2. Enter it in the settings of the plugin, with the address of Jellyfin. The plugin writes both to
   `~/.config/lab-jellyfin/config.json`.
3. Start a new session and ask a question, or try it in a terminal, in the folder of this skill:

   ```bash
   ./scripts/jellyfin-api.sh sessions
   ```

## What it can do

Your AI app runs these for you. Each goes after `./scripts/jellyfin-api.sh`.

| Command | What it does |
|---|---|
| `sessions` | Shows who is connected and what plays |
| `search <words> [--limit N]` | Searches everything |
| `item <id>` | Shows one item |
| `libraries`, `users`, `devices`, `tasks` | Lists them |
| `info` | Shows more about the server |
| `refresh <id>` | Downloads the details of an item again. The only one that changes something |

## When something is wrong

| What you see | What to do |
|---|---|
| `plugin config not found` or `set it in the plugin settings` | Enter the settings, and start a new session |
| It can't connect | Open the address in a browser. In a container, `localhost` is the container itself |
| `401` or `403` | The API key isn't right. Copy it again |
