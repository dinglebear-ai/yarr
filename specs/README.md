# API descriptions

These files describe the APIs of 7 apps. `cargo xtask gen-openapi` makes Yarr's actions for those
apps from them. To update one, download it again from the link, run that command, and read the
difference in `src/openapi/generated/`.

| File | App | Where it comes from |
|------|---------|--------|
| `sonarr.openapi.json`   | Sonarr (v3)   | [develop @ 47a64489](https://github.com/Sonarr/Sonarr/blob/47a64489a6ae17e73057a2b7b5fb7970b8b16323/src/Sonarr.Api.V3/openapi.json) |
| `radarr.openapi.json`   | Radarr (v3)   | [develop @ 7060903c](https://github.com/Radarr/Radarr/blob/7060903cb7e71ca3c0c8fd45b273f366e57d8d74/src/Radarr.Api.V3/openapi.json) |
| `prowlarr.openapi.json` | Prowlarr (v1) | [develop @ 13148816](https://github.com/Prowlarr/Prowlarr/blob/1314881651a95fa726c6c0edd7207c5162113a02/src/Prowlarr.Api.V1/openapi.json) |
| `seerr.openapi.yml` | Seerr | [seerr-team/seerr v3.5.2](https://github.com/seerr-team/seerr/blob/v3.5.2/seerr-api.yml) |
| `jellyfin.openapi.json` | Jellyfin      | [stable 12.4.0](https://api.jellyfin.org/openapi/jellyfin-openapi-stable.json) |
| `plex.openapi.yml`      | Plex          | [LukeHagar/plex-api-spec at 6726bfb](https://github.com/LukeHagar/plex-api-spec/blob/6726bfb2cfa81e863d6ad3bd8c40f88d86b98a13/plex-api-spec.yaml), made by users |

## Actions that are different or missing

- **Sonarr.** `get_rename_bulk`, which shows new file names before you rename, needs version 5. On an
  older Sonarr, use `get_rename` for each series, and leave out `language` in `get_series_lookup`.
- **Sonarr, Radarr and Prowlarr.** Signing in through a browser, signing out and resetting a password
  are left out. You can still reach those addresses with the `api_` actions.
- **Plex.** Yarr talks to your own Plex server. Actions for the plex.tv website, such as accounts and
  signing in, are left out. So are reading folders on the server, downloading problem reports, and
  addresses that change something although they look like reading.
  `get_nearest_metadata({id})` finds similar music for one item, and
  `list_sonically_similar({ids})` for several.

[The full list](../docs/TOOLS_ACTIONS_ENDPOINTS.md) names every address that is left out, and why.

## Apps without a description

For the other apps, the actions are written by hand, from the docs of each app. The comments in
`src/models/` name the address for each.

Tracearr has two sets of them. The 18 that start with `v2` follow
[the API of Tracearr 3.5.0](https://github.com/connorgallopo/Tracearr/blob/v3.5.0/apps/server/src/routes/publicV2.openapi.ts)
and only read:

```bash
yarr tracearr v2-history --page-size 25 --watched false
yarr tracearr v2-media --ref movie:tmdb:584
```

In a script, the first is `tracearr.trace_v2_history({page_size: 25, watched: false})`. To get the
next page, pass the `meta.nextCursor` of the answer as `cursor`, with the same filters. A page has
up to 100 rows, and up to 1,000 for the top and the watched media. The older actions use page
numbers, and only they can stop a stream. Tracearr's live feed of events isn't there, because it
never ends.

## Silo

We wrote `silo.openapi.yml` ourselves. It isn't Silo's own description. It has 12 actions that only
read, and uses the part of Silo that acts like Jellyfin. The answers list some of the fields, not
all.

Before you add to it, read
[the list of addresses](https://github.com/Silo-Server/silo-server/blob/d875cae7d631f32685bc21f40a49b5aa3313de6e/internal/jellycompat/router.go)
and the files beside it. Some addresses exist but do nothing. Also:

- `handlers_system.go` tells a Jellyfin version, not Silo's own.
- `handlers_items.go` and `query.go` only show what the profile may see.
- `handlers_sessions.go` only shows what plays with the same key.
- `auth_api_key.go` refuses Silo's own limited API keys here.
