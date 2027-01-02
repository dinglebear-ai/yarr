---
title: "Scripts"
created: 2026-05-22
updated: 2027-01-02
---

# Scripts

With `YARR_MCP_TOOL_MODE=codemode`, your AI app sees one tool, `yarr`. It takes a small JavaScript
program, runs it and gives back what the program returns. Your app writes these programs itself, so
you only need this page to write or check one. The code calls this Code Mode.

With `flat`, scripts work too: call the tool of one of your apps with `"action": "codemode"` and the
script as `code`. Without the setting, or with `atomic`, your AI app has no tool that runs scripts.
The command line can always run them.

```js
async () => {
  const queue = await radarr.get_queue();
  await radarr.post_command({ body: { name: "MoviesSearch", movieIds: [456] } });
  return { downloading: queue.records?.length };
}
```

Try one on the command line:

```bash
yarr codemode --code 'async () => sonarr.get_system_status()'
yarr codemode --file script.js
```

Or over the network, as the field `code` of the tool:

```json
{"name":"yarr","arguments":{"code":"async () => { const s = await sonarr.get_system_status(); return s.version; }"}}
```

## What a script can use

| Use | What it does |
|---|---|
| `sonarr.get_series()`, `qbittorrent.download_queue()` | An action of one of your apps. The name in front is the name in `YARR_SERVICES` |
| `codemode.search("add a movie")` | Finds actions. Each one comes with its name and what it needs |
| `codemode.describe("radarr.post_movie")` | Explains one action, or the shape of an answer |
| `api.sonarr.get(path)`, and `post`, `put`, `delete` | Uses any address of the app's own API |
| `callTool(action, params)` | Runs an action by its name |
| `codemode.snippets()`, `codemode.run(name, input)` | Lists your saved scripts, or runs one |
| `writeArtifact(path, text, options?)` | Saves a file. It ends up in `~/.yarr/codemode/artifacts/` and goes away after 7 days |
| `console.log(...)` | Adds a line to `logs` in the answer |

The answer has `result`, which is what the script returned, `calls` with every action it ran,
`logs`, and `artifacts` if it saved files.

[The full list](TOOLS_ACTIONS_ENDPOINTS.md) has every action.

## Limits

| What | Limit |
|---|---|
| Time | 30 seconds |
| Scripts at once | 4. Another one waits half a second and then fails |
| Size of a script | 64 KiB |
| Memory | 64 MiB |
| Answer | About 24,000 characters. A longer one is cut, and says so |
| Files | 64 for each run, 8 MiB each and 16 MiB together. 1 GiB in total |

You can change the first two in [Settings](CONFIG.md#scripts).

A script can't open files, websites or a shell. It only reaches your apps, through Yarr.

## Delete something

When a script wants to delete something, Yarr asks you first. If you say no, or your app can't show
the question, nothing is deleted. With the newest AI apps, Yarr first runs the script once without
changing anything, to see what it would delete. Then it asks, and runs it for real.

On the command line nothing asks.

## Save a script

```bash
yarr snippet save --name status --code 'async () => sonarr.get_system_status()' --description "Is Sonarr up?"
yarr snippet list
yarr snippet run --name status
yarr snippet delete --name status
```

A saved script can use `input`, which you give with `--input '{"id":1}'` or
`--input-file values.json`.

## The actions behind it

Scripts, the command line and the other tools all run the same actions. In a script, on the command
line and with `YARR_MCP_TOOL_MODE=flat`, an action takes:

| Field | What it is |
|---|---|
| `action` | The name, such as `service_status` or `download_queue` |
| `service` | The name of your app. Scripts and commands fill this in themselves |
| `path` | For the `api_` actions: an address of the app's own API, such as `/api/v3/system/status` |
| `body` | For `api_post` and `api_put`: what to send. `{}` if you leave it out |

There is no field to skip the question before deleting.

The [tool contract](MCP_SCHEMA.md) lists the basic actions with their permission. Yarr refuses an
address with `..` or a key in it.

### The actions of an app's own API

Sonarr, Radarr, Prowlarr, Seerr, Plex and Jellyfin each publish a description of their API. Yarr
makes its actions from that. On the command line you reach them with `op`:

```bash
yarr sonarr op get_series
yarr seerr op get_request --args '{"mediaType":"tv","sortDirection":"asc","take":5}'
yarr radarr op post_command --args '{"body":{"name":"MoviesSearch","movieIds":[456]}}'
```

Some actions are missing on purpose: Yarr can't do them faithfully, they sign people in through a
browser, or they could do damage.
[This table](TOOLS_ACTIONS_ENDPOINTS.md#generated-operations-spec-backed-services) has the numbers
and the reasons. Silo has 12 actions, which only read.

An answer that isn't text or JSON, such as a picture, comes back as base64.
