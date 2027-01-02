# Prowlarr

With this skill, your AI app can search all your indexers at once, and check, turn on, turn off or
remove them.

## Set it up

1. Copy the API key from **Settings > General > Security** in Prowlarr.
2. Enter it in the settings of the plugin, with the address of Prowlarr. The plugin writes both to
   `~/.config/lab-prowlarr/config.json`.
3. Start a new session and ask a question, or try it in a terminal, in the folder of this skill:

   ```bash
   ./scripts/prowlarr-api.sh indexers
   ```

## What it can do

Your AI app runs these for you. Each goes after `./scripts/prowlarr-api.sh`.

| Command | What it does |
|---|---|
| `search <words> [--torrents\|--usenet] [--category N] [--limit N]` | Searches all indexers |
| `tv-search --tvdb N [--season N] [--episode N]` | Searches for a TV show |
| `movie-search --imdb tt0111161` | Searches for a movie, by IMDb number or with `--tmdb` |
| `indexers [--verbose]` | Lists your indexers |
| `stats` | Shows how each indexer does |
| `test <number>`, `test-all` | Tests one indexer, or all |
| `enable <number>`, `disable <number>` | Turns an indexer on or off |
| `delete <number>` | Removes an indexer |
| `apps`, `sync` | Lists the apps that Prowlarr fills, and sends them your indexers |
| `status`, `health` | Says how Prowlarr is doing |

An indexer is a site that Prowlarr searches. Category 2000 is movies, and 5000 is TV.

## When something is wrong

| What you see | What to do |
|---|---|
| `plugin config not found` or `set it in the plugin settings` | Enter the settings, and start a new session |
| It can't connect | Open the address in a browser. In a container, `localhost` is the container itself |
| `401` or `403` | The API key isn't right. Copy it again |
