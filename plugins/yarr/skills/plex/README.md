# Plex

With this skill, your AI app can see what plays on Plex, search your libraries, and see what is new.

## Set it up

1. Get your Plex token. Open a movie in Plex on the web, and choose **Get Info > View XML**. The
   token is the part after `X-Plex-Token=` in the address. A code from plex.tv/claim is something
   else, and doesn't work here.
2. Enter it in the settings of the plugin, with the address of Plex. The plugin writes both to
   `~/.config/lab-plex/config.json`.
3. Start a new session and ask a question, or try it in a terminal, in the folder of this skill:

   ```bash
   ./scripts/plex-api.sh libraries
   ```

## What it can do

Your AI app runs these for you. Each goes after `./scripts/plex-api.sh`.

| Command | What it does |
|---|---|
| `sessions` | Shows what plays right now |
| `search <words> [--limit N]` | Searches all libraries |
| `recent [--limit N]` | Shows what was added last |
| `ondeck [--limit N]` | Shows what you can continue |
| `libraries` | Lists your libraries and their numbers |
| `library <number> [--limit N] [--offset N]` | Shows what is in one |
| `metadata <number>`, `children <number>` | Shows one item, or its seasons or episodes |
| `playlists`, `clients` | Lists playlists and players |
| `accounts`, `prefs` | Lists accounts and settings. Only for the owner |
| `info`, `identity` | Shows more about the server |
| `refresh <number>` | Looks for new files in a library. The only one that changes something |

A Plex token lets someone do everything on your server. Keep it secret.

## When something is wrong

| What you see | What to do |
|---|---|
| `plugin config not found` or `set it in the plugin settings` | Enter the settings, and start a new session |
| It can't connect | Open the address in a browser. In a container, `localhost` is the container itself |
| `401` or `403` | The token isn't right. Copy it again |
