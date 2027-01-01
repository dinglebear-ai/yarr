---
title: "Portable media-player adapters"
created: 2027-01-01
updated: 2027-01-01
---

# Portable media-player adapters

The portable layer adds normalized, service-scoped actions without replacing native Plex, Jellyfin, Audiobookshelf or Silo operations. IDs remain provider-native and must never be reused across services. The common progress unit is seconds. Missing progress is `null`, never a guessed zero. These are stored playback records, not active remote playback control.

| Action | Required parameters (in addition to service) | Optional | Scope |
|---|---|---|---|
| `player_capabilities` | none | none | read |
| `player_libraries` | none | none | read |
| `player_search` | library_id, query | limit (1–100) | read |
| `player_item` | id | — | read |
| `player_progress` | id | episode_id (Audiobookshelf only) | read |
| `player_set_progress` | id, position_seconds, duration_seconds | episode_id (Audiobookshelf only) | write |

`player_set_progress` is available only on Jellyfin and Audiobookshelf. Jellyfin resolves the authenticated user from its current-user API, verifies the actual item duration and calls the user's data endpoint. Audiobookshelf uses its scoped progress endpoint. Plex and Silo do not advertise writes: an active playback-session timeline is not a generic stored-progress update. Jellyfin requires a user token for the portable actions, not merely an administrative API key. Silo uses the compatibility listener's token-bound Jellyfin-shaped read operations.

Examples:

```sh
yarr plex player-capabilities
yarr jellyfin player-libraries
yarr abs player-search --library-id LIBRARY_ID --query "title"
yarr plex player-progress --id 123
```

Code Mode uses the same names, e.g. `await plex.player_libraries({})`; search/describe and flat MCP discovery advertise only supported provider/action pairs. Native generated operations and native Audiobookshelf actions remain available.

Libraries normalize to `id`, `title`, `type`. Search/details normalize to `id`, `title`, `type`, `description`, `year`, `duration_seconds`. Progress normalizes to `position_seconds`, `duration_seconds`, `finished`, with unavailable fields represented as null. No media stream URLs or credentials are returned.

Upstream evidence: Plex vendored spec `GET /library/sections/all`, `GET /hubs/search`, `GET /library/metadata/{ids}`; Jellyfin vendored OpenAPI `/Users/Me`, `/UserViews`, `/Items`, `/Items/{itemId}`, `/UserItems/{itemId}/UserData`; [Audiobookshelf API docs](https://api.audiobookshelf.org/); Silo compatibility listener `internal/jellycompat` source at d875cae7d631f32685bc21f40a49b5aa3313de6e.
