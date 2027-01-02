# Tautulli

With this skill, your AI app can see who watches what on Plex, what is popular, and when people
watch. It only reads.

## Set it up

1. Copy the API key from **Settings > Web Interface** in Tautulli, near the bottom. Turn on the API
   there first.
2. Enter it in the settings of the plugin, with the address of Tautulli. The plugin writes both to
   `~/.config/lab-tautulli/config.json`.
3. Start a new session and ask a question, or try it in a terminal, in the folder of this skill:

   ```bash
   ./scripts/tautulli-api.sh history --days 7 --limit 10
   ```

## What it can do

Your AI app runs these for you. Each goes after `./scripts/tautulli-api.sh`.

| Command | What it does |
|---|---|
| `activity` | Shows what plays right now |
| `history [--user U] [--days N] [--media-type T] [--search S] [--limit N]` | Shows what was watched |
| `user-stats [--user U] [--sort-by plays] [--days N]` | Shows how much each person watches |
| `popular [--media-type T] [--days N] [--limit N]` | Shows what is watched most |
| `recent [--section-id N] [--limit N]` | Shows what was added last |
| `libraries`, `library-stats --section-id N` | Shows your libraries, or numbers about one |
| `home-stats [--days N]` | Shows the numbers of Tautulli's home page |
| `plays-by-date`, `plays-by-day`, `plays-by-hour`, `plays-by-platform`, `plays-by-stream` | Shows when and how people watch. All take `--days N` |
| `concurrent-streams [--days N] [--peak]` | Shows how many streams ran at once |
| `metadata --rating-key N` | Shows one item |
| `server-info` | Shows more about the server |

`T` is `movie`, `episode` or `track`.

## When something is wrong

| What you see | What to do |
|---|---|
| `plugin config not found` or `set it in the plugin settings` | Enter the settings, and start a new session |
| It can't connect | Open the address in a browser. In a container, `localhost` is the container itself |
| `401` or `403` | The API key isn't right. Copy it again |
