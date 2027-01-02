# Radarr

With this skill, your AI app can look for movies in Radarr, and add and remove them, one by one or a
whole collection.

## Set it up

1. Copy the API key from **Settings > General > Security** in Radarr.
2. Enter it in the settings of the plugin, with the address of Radarr. The plugin writes both to
   `~/.config/lab-radarr/config.json`.
3. Start a new session and ask a question, or try it in a terminal, in the folder of this skill:

   ```bash
   ./scripts/radarr.sh search "Inception"
   ```

## What it can do

Your AI app runs these for you. Each goes after `./scripts/radarr.sh`.

| Command | What it does |
|---|---|
| `search <words>` | Finds movies, with their TMDB number |
| `exists <tmdb number>` | Says whether you already have a movie |
| `config` | Lists your folders and quality profiles |
| `add <tmdb number> [profile] [--no-search]` | Adds a movie and looks for it right away |
| `add-collection <collection number> [words] [--no-search]` | Adds every movie of a collection, and new ones when they come out |
| `remove <tmdb number> [--delete-files]` | Removes a movie. Its files stay, unless you add `--delete-files` |
| `collection-info <collection number>` | Shows one of your collections |
| `queue` | Shows what is downloading |
| `search-json <words>` | The same as `search`, as JSON |

TMDB is a website that gives every movie a number. `search` tells you the number, and the collection
a movie belongs to.

## When something is wrong

| What you see | What to do |
|---|---|
| `plugin config not found` or `set it in the plugin settings` | Enter the settings, and start a new session |
| It can't connect | Open the address in a browser. In a container, `localhost` is the container itself |
| `401` or `403` | The API key isn't right. Copy it again |
