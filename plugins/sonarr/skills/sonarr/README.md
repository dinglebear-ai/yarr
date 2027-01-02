# Sonarr

With this skill, your AI app can look for TV shows in Sonarr, add and remove them, and see what airs
this week.

## Set it up

1. Copy the API key from **Settings > General > Security** in Sonarr.
2. Enter it in the settings of the plugin, with the address of Sonarr. The plugin writes both to
   `~/.config/lab-sonarr/config.json`.
3. Start a new session and ask a question, or try it in a terminal, in the folder of this skill:

   ```bash
   ./scripts/sonarr.sh search "Breaking Bad"
   ```

## What it can do

Your AI app runs these for you. Each goes after `./scripts/sonarr.sh`.

| Command | What it does |
|---|---|
| `search <words>` | Finds shows, with their TVDB number |
| `exists <tvdb number>` | Says whether you already have a show |
| `config` | Lists your folders and quality profiles |
| `add <tvdb number> [profile] [--no-search]` | Adds a show and looks for it right away |
| `remove <tvdb number> [--delete-files]` | Removes a show. Its files stay, unless you add `--delete-files` |
| `calendar [days]` | Shows what airs in the next 7 days |
| `search-json <words>` | The same as `search`, as JSON |

TVDB is a website that gives every show a number. `search` tells you the number.

## When something is wrong

| What you see | What to do |
|---|---|
| `plugin config not found` or `set it in the plugin settings` | Enter the settings, and start a new session |
| It can't connect | Open the address in a browser. In a container, `localhost` is the container itself |
| `401` or `403` | The API key isn't right. Copy it again |
