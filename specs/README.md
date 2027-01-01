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
| `plex.openapi.yml`      | Plex          | github.com/LukeHagar/plex-api-spec `plex-api-spec.yaml` (main) |

Sonarr's `get_rename_bulk` previews renames on v5. Older servers should use
`get_rename` per series and omit the optional `language` on `get_series_lookup`.
New browser SSO, back-channel logout and password-reset flows are deliberately
omitted from generated Servarr callables. This is not a raw passthrough filter.

The remaining 5 services (Tautulli, SABnzbd, qBittorrent, Bazarr, Tracearr) have no
machine-readable spec; their operations are derived from the endpoint annotations in
`src/models/<svc>.rs` doc comments / published docs.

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
