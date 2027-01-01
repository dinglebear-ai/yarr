---
title: "Tools, Actions, Params, and Endpoints"
doc_type: "reference"
status: "active"
owner: "yarr"
audience:
  - "contributors"
  - "agents"
scope: "runtime"
source_of_truth: false
generated_by: "cargo xtask tool-docs"
last_reviewed: "2026-07-16"
---

# Tools, Actions, Params, and Endpoints

<!-- GENERATED: do not edit by hand. Run `cargo xtask tool-docs`. -->

The MCP surface is a single tool, `yarr`, which runs a Code Mode script (the
`codemode` action). Inside a script the fleet is reached through per-service
callables (`sonarr.get_series()`, `qbittorrent.download_queue()`), the
`api.<service>` raw passthrough, and `callTool`. This reference maps the
underlying action surface to the upstream HTTP endpoints it calls. Action names,
params, scopes, and mutability are read from the Rust action registry; curated
endpoint mappings are rendered from `xtask/src/tool_docs/endpoints.rs`.

## Service Kinds

There is one published MCP tool (`yarr`). The table below lists the service
*kinds* a configured service can take — each kind's capability, upstream API
prefix, and path allowlist (from `ServiceKind::descriptor()`). The 7 spec-backed
kinds (sonarr/radarr/prowlarr/overseerr/seerr/jellyfin/plex) expose supported upstream
operations as generated operations, with explicit omissions in the matrix below;
the rest keep curated commands and/or generic passthrough.

| Kind | Curated capability | API prefix | Path allowlist |
|---|---|---|---|
| `sonarr` | ArrManager | `/api/v3` | `/api/v3` |
| `radarr` | ArrManager | `/api/v3` | `/api/v3` |
| `prowlarr` | Indexer | `/api/v1` | `/api/v1` |
| `tautulli` | Stats | `/api/v2` | `/api, /api/v2` |
| `overseerr` | Requests | `/api/v1` | `/api/v1` |
| `seerr` | Requests | `/api/v1` | `/api/v1` |
| `bazarr` | Subtitles | `/api` | `/api, /api/v2` |
| `tracearr` | Trace | `/api/v1` | `/health, /api/v1, /api/v2/public` |
| `sabnzbd` | DownloadClient | `/api` | `/api, /api/v2` |
| `qbittorrent` | DownloadClient | `/api/v2` | `/api/v2` |
| `plex` | MediaServer | `(none)` | `/identity, /library, /status, /servers` |
| `jellyfin` | MediaServer | `(none)` | `/System, /Items, /Users, /Library, /Sessions` |

## Action Schema Metadata

Each service kind has a registry-derived action schema (it backs the per-service
callables and the `callTool` dispatch path; it is not published as a separate MCP
tool). Clients that understand schema extensions can read these fields instead of
scraping prose:

| Extension | Source | Purpose |
|---|---|---|
| `x-yarr-action-metadata` | `ACTION_SPECS` + `curated_commands()` | Per-action scope, params, mutability, destructive flag, capability, and allowed service kinds. |
| `x-yarr-service-metadata` | `ServiceKind::descriptor()` | Per-kind capability, auth style, API prefix, resource noun, and path allowlist. |
| `x-yarr-agent-guidance` | schema generator | Preferred first-pass reads, generic passthrough guidance, the elicitation model for destructive deletes, and response-shaping hints. |
| `properties.*.x-yarr-actions` | curated command descriptors | Lists which curated actions consume a lifted top-level param. |


## Generic Actions

| Action | Params | Scope | Mutates | Upstream call |
|---|---|---|---:|---|
| `service_status` | none | yarr:read | no | GET the kind default status path, e.g. Sonarr/Radarr `/api/v3/system/status`, Prowlarr `/api/v1/system/status`, Overseerr/Seerr `/api/v1/status`, Tautulli `/api/v2?cmd=get_server_info`, Bazarr `/api/system/status`, Tracearr `/health`, SABnzbd `/api?mode=version&output=json`, qBittorrent `/api/v2/app/version`, Plex `/identity`, Jellyfin `/System/Info/Public`. |
| `api_get` | `path` | yarr:write | no | `GET {path}`. |
| `api_post` | `path`, optional `body` | yarr:write | yes | `POST {path}` with JSON body. Runs immediately. |
| `api_put` | `path`, optional `body` | yarr:write | yes | `PUT {path}` with JSON body. Runs immediately. |
| `api_delete` | `path`, optional `body` | yarr:write | yes | `DELETE {path}` with optional JSON body. Runs immediately; destructive, so MCP elicits the connected client for confirmation before dispatch. |
| `help` | none | public | no | No upstream call; returns registry-derived action help. |
| `codemode` | `code` | yarr:write | yes | No direct upstream call; runs a Code Mode script that dispatches other actions. |
| `op` | `op`, optional `args` | yarr:write | yes | Dispatches a generated OpenAPI operation for a spec-backed service. |
| `snippet_list` | none | yarr:read | no | No upstream call; manages the Code Mode snippet store under the data dir. |
| `snippet_save` | `name`, `code`, optional `description` | yarr:write | yes | No upstream call; manages the Code Mode snippet store under the data dir. |
| `snippet_run` | `name`, optional `input` | yarr:write | yes | No upstream call; manages the Code Mode snippet store under the data dir. |
| `snippet_delete` | `name` | yarr:write | yes | No upstream call; manages the Code Mode snippet store under the data dir. |

## Generated Operations (spec-backed services)

`sonarr`, `radarr`, `prowlarr`, `overseerr`, `seerr`, `jellyfin`, and `plex` are generated
from their vendored OpenAPI specs (`cargo xtask gen-openapi` →
`src/openapi/generated/`). Every supported spec operation becomes a per-service callable
(`sonarr.get_series()`, `radarr.post_movie({ body })`) dispatched via the `op`
action; unsupported rows are explicitly omitted below. There are no hand-written
curated commands for these kinds. Discover them
with `codemode.search(query)` and inspect signatures / response types with
`codemode.describe(path)`. Direct local CLI scripts use the operator's local
trust boundary. MCP Code Mode re-authorizes every inner operation and requires
client elicitation for DELETEs; clients without elicitation support fail closed.

| Kind | Supported callables | Explicitly omitted operations |
|---|---:|---|
| `sonarr` | 233 | `get_by_path` (`GET /`): path parameter `path` has no matching placeholder |
| `radarr` | 236 | `get_by_path` (`GET /`): path parameter `path` has no matching placeholder |
| `prowlarr` | 127 | `get_by_path` (`GET /`): path parameter `path` has no matching placeholder |
| `overseerr` | 169 | `get_settings_plex_library` (`GET /api/v1/settings/plex/library`): parameter `enable` requires allowReserved serialization |
| `plex` | 341 | `accept_invite` (`PUT /api/invites/requests/{inviteId}`): alternate server (not local PMS)<br>`add_to_watchlist` (`POST /actions/addToWatchlist`): alternate server (not local PMS)<br>`add_user_webhook` (`POST /api/v2/user/webhooks`): alternate server (not local PMS)<br>`add_webhook` (`POST /webhooks`): alternate server (not local PMS)<br>`browse_filesystem` (`GET /services/browse`): server files outside media scope<br>`browse_filesystem_path` (`GET /services/browse/{base64path}`): server files outside media scope<br>`change_password` (`POST /users/password`): alternate server (not local PMS)<br>`claim_server` (`POST /myplex/claim`): Plex account management<br>`create_home_user` (`POST /home/users`): alternate server (not local PMS)<br>`create_legacy_pin` (`POST /pins.xml`): alternate server (not local PMS)<br>`create_o_auth_pin` (`POST /pins`): alternate server (not local PMS)<br>`delete_home_user` (`DELETE /home/users/{userId}`): alternate server (not local PMS)<br>`download_database_diagnostics` (`GET /diagnostics/databases`): server files outside media scope<br>`download_log_bundle` (`GET /diagnostics/logs`): server files outside media scope<br>`empty_trash_get` (`GET /library/sections/{sectionId}/emptyTrash`): GET can modify the library<br>`empty_trash_post` (`POST /library/sections/{sectionId}/emptyTrash`): use the existing PUT operation<br>`exchange_jwt_token` (`POST /auth/token`): alternate server (not local PMS)<br>`get_account_json` (`GET /users/account.json`): alternate server (not local PMS)<br>`get_account_xml` (`GET /users/account`): alternate server (not local PMS)<br>`get_auth_keys` (`GET /auth/keys`): alternate server (not local PMS)<br>`get_auth_nonce` (`GET /auth/nonce`): alternate server (not local PMS)<br>`get_claim_token` (`GET /claim/token.json`): alternate server (not local PMS)<br>`get_cloud_server` (`GET /cloud_server`): alternate server (not local PMS)<br>`get_features` (`GET /features`): alternate server (not local PMS)<br>`get_friends` (`GET /friends`): alternate server (not local PMS)<br>`get_geo_ip` (`GET /geoip`): alternate server (not local PMS)<br>`get_home` (`GET /home`): alternate server (not local PMS)<br>`get_home_users` (`GET /home/users`): alternate server (not local PMS)<br>`get_ip` (`GET /ip`): alternate server (not local PMS)<br>`get_legacy_resources` (`GET /api/resources`): alternate server (not local PMS)<br>`get_legacy_users` (`GET /api/users/`): alternate server (not local PMS)<br>`get_my_plex_account` (`GET /myplex/account`): Plex account management<br>`get_o_auth_pin` (`GET /pins/{pinId}`): alternate server (not local PMS)<br>`get_plex_downloads` (`GET /downloads/{channel}.json`): alternate server (not local PMS)<br>`get_progress` (`GET /:/progress`): GET can modify the library<br>`get_server_access_tokens` (`GET /server/access_tokens`): alternate server (not local PMS)<br>`get_server_details` (`GET /servers/{machineId}`): alternate server (not local PMS)<br>`get_server_resources` (`GET /resources`): alternate server (not local PMS)<br>`get_server_user_features` (`GET /server/users/features`): alternate server (not local PMS)<br>`get_token_details` (`GET /user`): alternate server (not local PMS)<br>`get_user_opt_outs` (`GET /user/{uuid}/settings/opt_outs`): alternate server (not local PMS)<br>`get_user_server` (`GET /server`): alternate server (not local PMS)<br>`get_user_webhooks` (`GET /api/v2/user/webhooks`): alternate server (not local PMS)<br>`get_users` (`GET /users`): alternate server (not local PMS)<br>`get_watchlist` (`GET /library/sections/watchlist/all`): alternate server (not local PMS)<br>`get_webhooks` (`GET /webhooks`): alternate server (not local PMS)<br>`get_websocket_notifications` (`GET /:/websockets/notifications`): requires a websocket<br>`link_o_auth_pin` (`PUT /pins/link`): alternate server (not local PMS)<br>`match_section_items` (`GET /library/sections/{sectionId}/match`): GET can modify the library<br>`optimize_library` (`GET /library/optimize`): GET can modify the library<br>`optimize_section` (`GET /library/sections/{sectionId}/optimize`): GET can modify the library<br>`ping` (`GET /ping`): alternate server (not local PMS)<br>`post_users_sign_in_data` (`POST /users/signin`): alternate server (not local PMS)<br>`refresh_section_get` (`GET /library/sections/{sectionId}/refresh`): GET can modify the library<br>`register_device_jwk` (`POST /auth/jwk`): alternate server (not local PMS)<br>`remove_from_watchlist` (`POST /actions/removeFromWatchlist`): alternate server (not local PMS)<br>`remove_share` (`DELETE /sharings/{userId}`): alternate server (not local PMS)<br>`search_discover` (`GET /library/search`): alternate server (not local PMS)<br>`share_server` (`POST /shared_servers`): alternate server (not local PMS)<br>`share_server_legacy` (`POST /servers/{machineId}/shared_servers`): alternate server (not local PMS)<br>`sign_out` (`DELETE /users/signout`): alternate server (not local PMS)<br>`switch_home_user` (`POST /home/users/{id}/switch`): alternate server (not local PMS)<br>`unmatch_section_items` (`GET /library/sections/{sectionId}/unmatch`): GET can modify the library<br>`update_home_user` (`PUT /home/users/{userId}`): alternate server (not local PMS)<br>`update_restricted_user` (`PUT /home/users/restricted/{userId}`): alternate server (not local PMS)<br>`update_share` (`PUT /sharings/{userId}`): alternate server (not local PMS)<br>`update_view_state_sync` (`PUT /user/view_state_sync`): alternate server (not local PMS) |
| `jellyfin` | 346 | none |

The generator omits an operation only when its OpenAPI serialization cannot be represented losslessly. Omitted rows are not callable through `op`; use a reviewed generic passthrough only when the service path allowlist permits it.


## Tautulli Actions

Tools: tautulli.

| Action | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|
| `stats_activity` | none | yarr:read | no | tautulli: `GET /api/v2?cmd=get_activity` |  |
| `stats_history` | optional `start`, optional `length`, optional `user` | yarr:read | no | tautulli: `GET /api/v2?cmd=get_history[&start=&length=&user=]` |  |
| `stats_users` | none | yarr:read | no | tautulli: `GET /api/v2?cmd=get_users` | Returns ID, username and active/archive flags, not play counts. |
| `stats_libraries` | none | yarr:read | no | tautulli: `GET /api/v2?cmd=get_library_names` | Returns section ID, name, type and archive flag, not analytics. |
| `stats_refresh_libraries` | none | yarr:write | yes | tautulli: `GET /api/v2?cmd=refresh_libraries_list` | Runs immediately (not destructive). |
| `stats_refresh_users` | none | yarr:write | yes | tautulli: `GET /api/v2?cmd=refresh_users_list` | Runs immediately (not destructive). |
| `stats_delete_image_cache` | none | yarr:write | yes | tautulli: `GET /api/v2?cmd=delete_image_cache` | Runs immediately; destructive, so MCP elicits the connected client for confirmation before dispatch. |

## SABnzbd And qBittorrent Actions

Tools: sabnzbd, qbittorrent.

| Action | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|
| `download_queue` | none | yarr:read | no | sabnzbd: `GET /api?mode=queue&output=json` | qBittorrent uses `GET /api/v2/torrents/info`. |
| `download_history` | optional `start`, optional `limit`, optional `failed_only` | yarr:read | no | sabnzbd: `GET /api?mode=history&output=json` | SABnzbd only. `yarr sabnzbd history --start 0 --limit 50 --failed-only`. Returns slim slots including storage and failure reason; limit 1–500. |
| `download_add` | `url` | yarr:write | yes | sabnzbd: `GET /api?mode=addurl&name=<url>&output=json` | qBittorrent uses form `POST /api/v2/torrents/add` with `urls=<url>`. Runs immediately. |
| `download_pause` | optional `id`, optional `hash` | yarr:write | yes | sabnzbd: one: `GET /api?mode=queue&name=pause&value=<id>&output=json`; all: `GET /api?mode=pause&output=json` | qBittorrent uses form `POST /api/v2/torrents/stop` with `hashes=<hash-or-all>`. Runs immediately. |
| `download_resume` | optional `id`, optional `hash` | yarr:write | yes | sabnzbd: one: `GET /api?mode=queue&name=resume&value=<id>&output=json`; all: `GET /api?mode=resume&output=json` | qBittorrent uses form `POST /api/v2/torrents/start` with `hashes=<hash-or-all>`. Runs immediately. |
| `download_remove` | optional `id`, optional `hash`, optional `delete_files` | yarr:write | yes | sabnzbd: `GET /api?mode=queue&name=delete&value=<id>[&del_files=1]&output=json` | SABnzbd requires explicit IDs, not `all`. If not all requested IDs are confirmed, inspect the queue before retrying. qBittorrent uses form `POST /api/v2/torrents/delete` with `hashes=<hash>` and `deleteFiles={true|false}`. Runs immediately; destructive, so MCP elicits the connected client for confirmation before dispatch. |

## Bazarr Subtitle Actions

Tools: bazarr.

| Action | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|
| `subtitles_status` | none | yarr:read | no | bazarr: `GET /api/system/status` |  |
| `subtitles_movies` | optional `start`, optional `length` | yarr:read | no | bazarr: `GET /api/movies[?start=&length=]` |  |
| `subtitles_episodes` | optional `series_ids`, optional `episode_ids` | yarr:read | no | bazarr: `GET /api/episodes` with repeated `seriesid[]` or `episodeid[]` | Exactly one selector. Positive Sonarr IDs, not pagination. CLI: `yarr bazarr episodes --series-id 42` or repeat `--episode-id`. Code Mode: `bazarr.subtitles_episodes({episode_ids:[3,4]})`. |
| `subtitles_wanted_episodes` | optional `start`, optional `length` | yarr:read | no | bazarr: `GET /api/episodes/wanted[?start=&length=]` |  |
| `subtitles_wanted_movies` | optional `start`, optional `length` | yarr:read | no | bazarr: `GET /api/movies/wanted[?start=&length=]` |  |
| `subtitles_providers` | none | yarr:read | no | bazarr: `GET /api/providers` |  |
| `subtitles_languages` | none | yarr:read | no | bazarr: `GET /api/system/languages` |  |

## Tracearr Actions

Tools: tracearr.

| Action | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|
| `trace_v2_servers` | none | yarr:read | no | tracearr: `GET /api/v2/public/servers` | List monitored servers. |
| `trace_v2_libraries` | none | yarr:read | no | tracearr: `GET /api/v2/public/libraries` | List indexed libraries. |
| `trace_v2_streams` | optional `server_id`, optional `summary` | yarr:read | no | tracearr: `GET /api/v2/public/streams` | Active streams, optionally summary only. |
| `trace_v2_violations` | optional `cursor`, optional `page_size`, optional `server_id`, optional `user_id`, optional `server_user_id`, optional `rule_id`, optional `severity`, optional `acknowledged`, optional `since`, optional `until` | yarr:read | no | tracearr: `GET /api/v2/public/violations` | Violations by server, user, rule, severity or time. |
| `trace_v2_violation` | `id` | yarr:read | no | tracearr: `GET /api/v2/public/violations/{id}` | Violation details by UUID. |
| `trace_v2_history` | optional `cursor`, optional `page_size`, optional `user_id`, optional `server_id`, optional `media_id`, optional `rating_key`, optional `imdb_id`, optional `tmdb_id`, optional `tvdb_id`, optional `media_type`, optional `watched`, optional `since`, optional `until` | yarr:read | no | tracearr: `GET /api/v2/public/history` | Session history by user, server, media or time. |
| `trace_v2_users` | optional `cursor`, optional `page_size`, optional `include_removed` | yarr:read | no | tracearr: `GET /api/v2/public/users` | List identities, optionally including removed accounts. |
| `trace_v2_user` | `id` | yarr:read | no | tracearr: `GET /api/v2/public/users/{id}` | User details by identity UUID. |
| `trace_v2_user_stats` | `id` | yarr:read | no | tracearr: `GET /api/v2/public/users/{id}/stats` | Playback stats by identity UUID. |
| `trace_v2_user_history` | `id`, optional `cursor`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v2/public/users/{id}/history` | Playback history by identity UUID. |
| `trace_v2_media` | `ref` | yarr:read | no | tracearr: `GET /api/v2/public/media/{ref}` | Media details by UUID or provider ref (movie:tmdb:584). |
| `trace_v2_media_children` | `ref` | yarr:read | no | tracearr: `GET /api/v2/public/media/{ref}/children` | Children by media UUID or provider ref. |
| `trace_v2_media_stats` | `ref` | yarr:read | no | tracearr: `GET /api/v2/public/media/{ref}/stats` | Playback totals by media UUID or provider ref. |
| `trace_v2_media_history` | `ref`, optional `cursor`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v2/public/media/{ref}/history` | Playback history by media UUID or provider ref. |
| `trace_v2_media_watchers` | `ref`, optional `window`, optional `server_id` | yarr:read | no | tracearr: `GET /api/v2/public/media/{ref}/watchers` | Watchers by media ref; window all_time, last_7 or last_30. |
| `trace_v2_recently_added` | optional `cursor`, optional `page_size`, optional `server_id`, optional `library_id`, optional `media_type`, optional `include_removed` | yarr:read | no | tracearr: `GET /api/v2/public/recently-added` | Recent additions, optionally including removed records. |
| `trace_v2_watched_media` | `media_type`, optional `user_id`, optional `server_id`, optional `min_state`, optional `cursor`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v2/public/watched-media` | Watched movie, show or episode rollups; min_state watched or partial. |
| `trace_v2_top_media` | `media_type`, optional `days`, optional `server_id`, optional `sort`, optional `cursor`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v2/public/top-media` | Top movie or show rankings by plays, watch_time or viewers (1–365 days). |
| `trace_health` | none | yarr:read | no | tracearr: `GET /api/v1/public/health` |  |
| `trace_stats` | none | yarr:read | no | tracearr: `GET /api/v1/public/stats` |  |
| `trace_today` | optional `timezone` | yarr:read | no | tracearr: `GET /api/v1/public/stats/today[?timezone=]` |  |
| `trace_activity` | optional `period` | yarr:read | no | tracearr: `GET /api/v1/public/activity[?period=]` |  |
| `trace_streams` | optional `summary` | yarr:read | no | tracearr: `GET /api/v1/public/streams[?summary=true]` |  |
| `trace_users` | optional `page`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v1/public/users[?page=&pageSize=]` |  |
| `trace_violations` | optional `page`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v1/public/violations[?page=&pageSize=]` |  |
| `trace_history` | optional `page`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v1/public/history[?page=&pageSize=]` |  |
| `trace_terminate_stream` | `id`, optional `reason` | yarr:write | yes | tracearr: `POST /api/v1/public/streams/{id}/terminate` | Optional JSON `reason`; destructive, so MCP elicits the connected client for confirmation before dispatch. |

## Shelfmark Actions

Upstream: Shelfmark 1.9.2. `X-Api-Key` is injected from the configured API key.
The read-only upstream key permits only `shelfmark_stats` and unauthenticated
health; other actions need the regular upstream key. The gateway's read/write
authorization is checked independently.

| Action | Params | Scope | Mutates | Upstream call |
|---|---|---|---|---|
| `shelfmark_stats` | none | yarr:read | no | GET /api/stats |
| `shelfmark_queue` | none | yarr:read | no | GET /api/status |
| `shelfmark_active` | none | yarr:read | no | GET /api/downloads/active |
| `shelfmark_providers` | none | yarr:read | no | GET /api/metadata/providers |
| `shelfmark_search` | query; optional provider, content_type, limit, page | yarr:read | no | GET /api/metadata/search |
| `shelfmark_requests` | optional limit, offset | yarr:read | no | GET /api/requests |
| `shelfmark_add_request` | title, author, provider, provider_id, content_type; optional source, note | yarr:write | yes | POST /api/requests (book-level, upstream policy) |
| `shelfmark_cancel` | id | yarr:write | yes, destructive confirmation | DELETE /api/download/{id}/cancel |

See [Shelfmark v1.9.2 route coverage](SHELFMARK_API.md) for the additional curated actions and excluded endpoints.

## MeTube Actions

Upstream: [MeTube](https://github.com/alexta69/metube) HTTP API. Configure
`YARR_METUBE_URL=http://metube:8081`; `service_status` uses `GET /version`.
URL actions accept public HTTPS YouTube media URLs only and the configured
output location. Raw HTTP passthrough, arbitrary options, cookies and file
removal are not exposed. All queue operations target a single item.

| Action | Params | Scope | Mutates | Upstream call |
|---|---|---|---|---|
| `metube_history` | none | yarr:read | no | GET /history |
| `metube_formats` | none | yarr:read | no | GET /formats |
| `metube_presets` | none | yarr:read | no | GET /presets |
| `metube_subscriptions` | none | yarr:read | no | GET /subscriptions |
| `metube_add` | url; optional download_type, format, quality, pending | yarr:write | yes | POST /add |
| `metube_start` | id | yarr:write | yes | POST /start |
| `metube_cancel` | id | yarr:write | yes, destructive confirmation | POST /delete (queue) |
| `metube_clear` | id | yarr:write | yes, destructive confirmation | POST /delete (done, delete_files=false) |

`metube_formats` exposes the current upstream format catalog. Enqueue defaults
to video, best quality; `--pending` leaves the item pending rather than starting.
A request timeout does not prove that an enqueue failed; inspect history before
retrying. Tests use a local HTTP fixture, not a live media download.

## Audiobookshelf Actions

Upstream: [Audiobookshelf API reference](https://api.audiobookshelf.org/) and
[v3.0.1](https://github.com/advplyr/audiobookshelf/tree/v3.0.1). Configure URL
and a least-privileged user's bearer API token. Status uses `GET /status`.
No account administration, arbitrary raw HTTP, or media file access is exposed.

| Action | Params | Scope | Mutates | Upstream call |
|---|---|---|---|---|
| `abs_libraries` | none | yarr:read | no | GET /api/libraries |
| `abs_items` | library_id; optional limit, page (zero-based) | yarr:read | no | GET /api/libraries/{id}/items |
| `abs_search` | library_id, query; optional limit | yarr:read | no | GET /api/libraries/{id}/search |
| `abs_item` | id; optional episode_id | yarr:read | no | GET /api/items/{id} (expanded, progress) |
| `abs_in_progress` | optional limit | yarr:read | no | GET /api/me/items-in-progress |
| `abs_progress` | id; optional episode_id | yarr:read | no | GET /api/me/progress/{id}[/{episode}] |
| `abs_set_progress` | id, position_seconds, duration_seconds; optional episode_id | yarr:write | yes | PATCH /api/me/progress/{id}[/{episode}] |

Position and duration are integer seconds. The exact end marks complete;
Audiobookshelf also applies its own completion behavior near the end. Progress
is always scoped to the configured authenticated user. All tests use a fixture.

## Additional Generic Passthrough Families

In addition to their curated actions above, `bazarr` and `tracearr` support
`api_get`, `api_post`, `api_put`, and `api_delete` for reviewed endpoints within
the path allowlists from `ServiceKind::descriptor()`.

| Service | Useful endpoint families |
|---|---|
| `bazarr` | `/api/system/status`, `/api/system/health`, `/api/system/jobs`, `/api/system/tasks`, `/api/movies`, `/api/series`, `/api/movies/subtitles`, `/api/episodes/subtitles`, `/api/subtitles`, `/api/movies/wanted`, `/api/episodes/wanted`, `/api/movies/history`, `/api/episodes/history`, `/api/movies/blacklist`, `/api/episodes/blacklist`, `/api/providers`, `/api/plex/oauth/pin`, `/api/plex/oauth/logout`, `/api/plex/webhook/list` |
| `tracearr` | `/health`, `/api/v1/public/health`, `/api/v1/public/stats`, `/api/v1/public/stats/today`, `/api/v1/public/activity`, `/api/v1/public/streams`, `/api/v1/public/streams/{id}/terminate`, `/api/v1/public/users`, `/api/v1/public/violations`, `/api/v1/public/history`, `/api/v1/debug/sessions`, `/api/v1/debug/violations`, `/api/v1/debug/rules`, `/api/v1/debug/library`, `/api/v1/debug/users`, `/api/v1/debug/servers`, `/api/v1/debug/reset` |

These are exercised through the generic passthrough (`yarr <service> get|post|put|delete`)
and the live `cli` suite; the spec-backed services are covered exhaustively by the
`contract` suite (`cargo xtask live --suite contract`).

## CLI Verb Mapping

The CLI is service-grouped (`yarr <service> <verb>`). Only the curated
capabilities below have friendly verbs; the spec-backed services use
`yarr <service> op <operation>` (generated operations) or the generic
`get/post/put/delete` passthrough. Verb tables are read from the CLI registry.

| Capability | CLI verbs |
|---|---|
| DownloadClient | `queue`, `history`, `add`, `pause`, `resume`, `remove` |
| Stats | `activity`, `history`, `users`, `libraries`, `refresh-libraries`, `refresh-users`, `delete-image-cache` |
| Subtitles | `status-info`, `movies`, `episodes`, `wanted-episodes`, `wanted-movies`, `providers`, `languages` |
| Trace | `v2-servers`, `v2-libraries`, `v2-streams`, `v2-violations`, `v2-violation`, `v2-history`, `v2-users`, `v2-user`, `v2-user-stats`, `v2-user-history`, `v2-media`, `v2-media-children`, `v2-media-stats`, `v2-media-history`, `v2-media-watchers`, `v2-recently-added`, `v2-watched-media`, `v2-top-media`, `health`, `stats`, `today`, `activity`, `streams`, `users`, `violations`, `history`, `terminate-stream` |
