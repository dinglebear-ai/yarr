# Bazarr

With this skill, your AI app can see which subtitles are missing, and have Bazarr look for them.

## Set it up

1. Copy the API key from **Settings > General > Security** in Bazarr.
2. Enter it in the settings of the plugin, with the address of Bazarr. The plugin writes both to
   `~/.config/lab-bazarr/config.json`.
3. Start a new session and ask a question, or try it in a terminal, in the folder of this skill:

   ```bash
   ./scripts/bazarr-api.sh wanted-movies
   ```

## What it can do

Your AI app runs these for you. Each goes after `./scripts/bazarr-api.sh`.

| Command | What it does |
|---|---|
| `wanted-movies`, `wanted-series` | Lists missing subtitles |
| `search-movie <radarr number>` | Looks for subtitles for a movie |
| `search-episode <sonarr episode number>` | Looks for subtitles for an episode |
| `providers` | Lists the sites that Bazarr searches |
| `status`, `badges` | Shows how Bazarr is doing |
| `get <path>` | Reads any other address of the API |

The addresses of Bazarr's API differ between versions. If a command says HTTP 404, look in Bazarr at
`/api`.

## When something is wrong

| What you see | What to do |
|---|---|
| `plugin config not found` or `set it in the plugin settings` | Enter the settings, and start a new session |
| It can't connect | Open the address in a browser. In a container, `localhost` is the container itself |
| `401` or `403` | The API key isn't right. Copy it again |
