# Vendored OpenAPI specs

Authoritative upstream API specs, vendored as the **source of truth** for the
Code Mode typed operation client codegen (see `xtask` generator + `src/codemode`).
Re-fetch with the URLs below when bumping.

| File | Service | Source |
|------|---------|--------|
| `sonarr.openapi.json`   | Sonarr (v3)   | [develop @ 47a64489](https://github.com/Sonarr/Sonarr/blob/47a64489a6ae17e73057a2b7b5fb7970b8b16323/src/Sonarr.Api.V3/openapi.json) |
| `radarr.openapi.json`   | Radarr (v3)   | [develop @ 7060903c](https://github.com/Radarr/Radarr/blob/7060903cb7e71ca3c0c8fd45b273f366e57d8d74/src/Radarr.Api.V3/openapi.json) |
| `prowlarr.openapi.json` | Prowlarr (v1) | [develop @ 13148816](https://github.com/Prowlarr/Prowlarr/blob/1314881651a95fa726c6c0edd7207c5162113a02/src/Prowlarr.Api.V1/openapi.json) |
| `overseerr.openapi.yml` | Overseerr     | github.com/sct/overseerr `overseerr-api.yml` (develop) |
| `seerr.openapi.yml` | Seerr | [seerr-team/seerr v3.5.2](https://github.com/seerr-team/seerr/blob/v3.5.2/seerr-api.yml) |
| `jellyfin.openapi.json` | Jellyfin      | [stable 12.4.0](https://api.jellyfin.org/openapi/jellyfin-openapi-stable.json) |
| `plex.openapi.yml`      | Plex          | [LukeHagar/plex-api-spec at 6726bfb](https://github.com/LukeHagar/plex-api-spec/blob/6726bfb2cfa81e863d6ad3bd8c40f88d86b98a13/plex-api-spec.yaml) (community) |

Sonarr's `get_rename_bulk` previews renames on v5. Older servers should use
`get_rename` per series and omit the optional `language` on `get_series_lookup`.
New browser SSO, back-channel logout and password-reset flows are deliberately
omitted from generated Servarr callables. This is not a raw passthrough filter.

Plex targets the configured local media server. Operation and path server overrides
(including plex.tv account, sign-in, user and resource calls) are omitted, not
redirected. See the generated omissions for the other exclusions, including unsafe
GET aliases, diagnostics archives, filesystem browsing and WebSocket transport.
`get_nearest_metadata({id})` complements `list_sonically_similar({ids})`;
`discover_devices` now uses GET. The existing subtitle search/download split and
the original refresh, trash and collection-removal methods are preserved.

Curated services use endpoint annotations in `src/models/<svc>.rs` and published docs.
Tracearr v2 follows the [3.5.0 public contract](https://github.com/connorgallopo/Tracearr/blob/v3.5.0/apps/server/src/routes/publicV2.openapi.ts).
Use `yarr tracearr v2-history --page-size 25 --watched false` or
`tracearr.trace_v2_history({page_size: 25, watched: false})`. Pass the returned
`meta.nextCursor` as `cursor` on the next request with the same filters. Most
pages allow 1–100 rows; top and watched media allow up to 1000. Use
`v2-media --ref movie:tmdb:584` or a canonical UUID. These 18 REST reads are
separate from v1: existing page numbers and stream termination remain on v1.
The streaming SSE events feed is not a bounded JSON read and has no curated action.

## Silo

`silo.openapi.yml` is **Yarr-maintained**, not Silo's native v2 OpenAPI
document. It describes 12 read operations on the Jellyfin compatibility
listener. Response models list selected fields, not a full wire schema.
Before extending it, check the [route table](https://github.com/Silo-Server/silo-server/blob/d875cae7d631f32685bc21f40a49b5aa3313de6e/internal/jellycompat/router.go)
and the corresponding handlers in that folder. Stub handlers are not
capabilities. In particular:

- `handlers_system.go` reports an emulated server version.
- `handlers_items.go` and `query.go` define profile-scoped browsing and search.
- `handlers_sessions.go` limits playback results to the current token.
- `auth_api_key.go` rejects scoped native API keys on the compatibility routes.
