# Seerr

With this skill, your AI app can search for movies and shows, ask for them, and approve, decline or
delete what others asked for.

## Set it up

1. Copy the API key from **Settings > General** in Seerr.
2. Enter it in the settings of the plugin, with the address of Seerr. The plugin writes both to
   `~/.config/lab-seerr/config.json`.
3. Start a new session and ask a question, or try it in a terminal, in the folder of this skill:

   ```bash
   node scripts/search.mjs "Dune" --type movie
   ```

## What it can do

Your AI app runs these for you. Each is a file in `scripts/`, which you start with `node`.

| Command | What it does |
|---|---|
| `search.mjs <words> [--type movie\|tv] [--limit N]` | Finds movies and shows, with their TMDB number |
| `request.mjs <title> --type movie\|tv --mediaId N [--seasons 1,2] [--is4k]` | Asks for one. Without `--seasons` you get all seasons |
| `requests.mjs [--filter F] [--limit N]` | Lists requests |
| `requests-enriched.mjs [--filter F]` | The same, with what Radarr and Sonarr say |
| `request-by-id.mjs <number>` | Shows one request |
| `approve-request.mjs <number>`, `decline-request.mjs <number>` | Says yes or no to a request |
| `delete-request.mjs <number>` | Deletes a request |
| `monitor.mjs [--interval 30] [--filter F]` | Keeps looking, and says when a request changes |

- `F` is `all`, `pending`, `approved`, `processing`, `available`, `unavailable`, `failed`,
  `completed` or `deleted`.
- 4K only works if Seerr has a Radarr or Sonarr for 4K.
- `request.mjs` with `--yes` takes the first match. Without it, search first, and give the number.

## When something is wrong

| What you see | What to do |
|---|---|
| `Missing required environment variable` | Enter the settings, and start a new session |
| It can't connect | Open the address in a browser. In a container, `localhost` is the container itself |
| `401` or `403` | The API key isn't right. Copy it again |
