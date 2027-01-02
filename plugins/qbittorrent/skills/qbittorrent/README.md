# qBittorrent

With this skill, your AI app can see, add, pause and remove torrents in qBittorrent, and set speed
limits.

## Set it up

1. In qBittorrent, open **Tools > Options > Web UI**. Turn on the web interface, and choose a name
   and password.
2. Enter it in the settings of the plugin, with the address of qBittorrent. The plugin writes both
   to `~/.config/lab-qbittorrent/config.json`.
3. Start a new session and ask a question, or try it in a terminal, in the folder of this skill:

   ```bash
   ./scripts/qbit-api.sh list --filter downloading
   ```

## What it can do

Your AI app runs these for you. Each goes after `./scripts/qbit-api.sh`.

| Command | What it does |
|---|---|
| `list [--filter F] [--category C] [--tag T] [--limit N]` | Lists torrents. `F` is `downloading`, `seeding`, `paused` and so on |
| `info <hash>`, `files <hash>`, `trackers <hash>` | Shows more about one torrent |
| `add <address> [--category C] [--paused]` | Adds a torrent or magnet link |
| `add-file <file> [--category C] [--paused]` | Adds a torrent file |
| `pause <hash\|all>`, `resume <hash\|all>` | Pauses or continues |
| `delete <hash> [--files]` | Removes a torrent. Its files stay, unless you add `--files` |
| `recheck <hash>`, `reannounce <hash>` | Checks the files again, or asks the trackers again |
| `set-category`, `add-tags`, `remove-tags` | Changes one torrent. Give its hash and the new value |
| `transfer`, `speedlimit` | Shows the speed now, and the limits |
| `set-speedlimit [--down 5M] [--up 1M]` | Sets the limits |
| `toggle-alt-speed` | Switches to the second set of limits, and back |
| `categories`, `tags`, `preferences`, `version` | Shows more about qBittorrent |

A hash is the long code that names a torrent. `list` shows it.

## When something is wrong

| What you see | What to do |
|---|---|
| `plugin config not found` or `set it in the plugin settings` | Enter the settings, and start a new session |
| It can't connect | Open the address in a browser. In a container, `localhost` is the container itself |
| `401` or `403` | The name or password isn't right. Copy it again |
