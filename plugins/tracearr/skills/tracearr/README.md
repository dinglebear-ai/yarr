# Tracearr

With this skill, your AI app can see streams, servers and warnings in Tracearr. It only reads.

## Set it up

1. Look in Tracearr's settings for an API key. You only need one if your Tracearr asks for it.
2. Enter it in the settings of the plugin, with the address of Tracearr. The plugin writes both to
   `~/.config/lab-tracearr/config.json`.
3. Start a new session and ask a question, or try it in a terminal, in the folder of this skill:

   ```bash
   ./scripts/tracearr-api.sh streams
   ```

## What it can do

Your AI app runs these for you. Each goes after `./scripts/tracearr-api.sh`.

| Command | What it does |
|---|---|
| `streams` | Shows what plays right now |
| `servers`, `libraries` | Lists them |
| `alerts` | Shows warnings, such as a shared account. `violations` does the same |
| `health` | Says whether Tracearr answers |
| `api-docs`, `v2-docs` | Shows the description of its API |
| `get <path>` | Reads any other address of the API |

## When something is wrong

| What you see | What to do |
|---|---|
| `plugin config not found` or `set it in the plugin settings` | Enter the settings, and start a new session |
| It can't connect | Open the address in a browser. In a container, `localhost` is the container itself |
| `401` or `403` | The API key isn't right. Copy it again |
