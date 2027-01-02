---
title: "Players"
created: 2027-01-01
updated: 2027-01-02
---

# Players

Plex, Jellyfin, Audiobookshelf and Silo all work in their own way. These 6 actions work the same in
each of them, so one script can use any player:

| Action | Command | What it does | What it needs |
|---|---|---|---|
| `player_capabilities` | `player-capabilities` | Says which of these actions the player has | |
| `player_libraries` | `player-libraries` | Lists the libraries | |
| `player_search` | `player-search` | Searches one library | `library_id` and `query`. `limit` is 1 to 100 |
| `player_item` | `player-item` | Shows one film, book or series | `id` |
| `player_progress` | `player-progress` | Shows how far you are | `id`. For a podcast also `episode_id` |
| `player_set_progress` | `player-set-progress` | Sets how far you are | `id`, `position_seconds` and `duration_seconds`. For a podcast also `episode_id` |

The last one needs the permission `yarr:write` and only works with Jellyfin and Audiobookshelf. The
others need `yarr:read`.

```sh
yarr plex player-capabilities
yarr jellyfin player-libraries
yarr abs player-search --library-id LIBRARY_ID --query "title"
yarr plex player-progress --id 123
```

In a script: `await plex.player_libraries({})`.

## Good to know

- **Times are in seconds.** When a player doesn't know something, you get `null`, not 0.
- **Each player has its own numbers.** An `id` from Plex means nothing to Jellyfin.
- **Progress is what the player saved.** These actions don't start, pause or steer what is playing
  now.
- **Jellyfin needs the token of a user** in `YARR_JELLYFIN_TOKEN`. With an admin's API key it
  doesn't know whose progress you mean.
- **You only see and change your own progress,** of the user the token belongs to.
- **No links to the media.** The answers never have the address of a stream, or a key.

## What you get back

| Action | Fields |
|---|---|
| Libraries | `id`, `title`, `type` |
| Search, and one item | `id`, `title`, `type`, `description`, `year`, `duration_seconds` |
| Progress | `position_seconds`, `duration_seconds`, `finished` |

Each player also keeps all its own actions. See [the full list](TOOLS_ACTIONS_ENDPOINTS.md).

## Where this comes from

For people who work on the code. These are the addresses that the actions use:

- Plex: `GET /library/sections/all`, `GET /hubs/search` and `GET /library/metadata/{ids}`, from the
  description in `specs/`.
- Jellyfin: `/Users/Me`, `/UserViews`, `/Items`, `/Items/{itemId}` and
  `/UserItems/{itemId}/UserData`, from the description in `specs/`.
- Audiobookshelf: [its API docs](https://api.audiobookshelf.org/).
- Silo: `internal/jellycompat` in its code, at commit `d875cae7d631f32685bc21f40a49b5aa3313de6e`.
