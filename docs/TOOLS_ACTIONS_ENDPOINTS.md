---
title: "Tools, Actions, Params, and Endpoints"
created: 2026-06-18
updated: 2027-01-01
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

By default (`YARR_MCP_TOOL_MODE=atomic`) every operation is its own MCP tool, such
as `sonarr__op__get_series`. `flat` has one tool per configured service, and
`codemode` has a single tool, `yarr`, which runs a script. Inside a script the apps are reached through per-service
callables (`sonarr.get_series()`, `qbittorrent.download_queue()`), the
`api.<service>` raw passthrough, and `callTool`. This reference maps the
underlying action surface to the upstream HTTP endpoints it calls. Action names,
params, scopes, and mutability are read from the Rust action registry; curated
endpoint mappings are rendered from `xtask/src/tool_docs/endpoints.rs`.

## Service Kinds

The table below lists the service
*kinds* a configured service can take — each kind's capability, upstream API
prefix, and path allowlist (from `ServiceKind::descriptor()`). Spec-backed
kinds expose supported upstream
operations as generated operations, with explicit omissions in the matrix below;
the rest keep curated commands and/or generic passthrough.

| Kind | Curated capability | API prefix | Path allowlist |
|---|---|---|---|
| `sonarr` | ArrManager | `/api/v3` | `/api/v3` |
| `radarr` | ArrManager | `/api/v3` | `/api/v3` |
| `prowlarr` | Indexer | `/api/v1` | `/api/v1` |
| `tautulli` | Stats | `/api/v2` | `/api, /api/v2` |
| `seerr` | Requests | `/api/v1` | `/api/v1` |
| `bazarr` | Subtitles | `/api` | `/api, /api/v2` |
| `tracearr` | Trace | `/api/v1` | `/health, /api/v1, /api/v2/public` |
| `shelfmark` | Shelfmark | `/api` | `/api/health, /api/stats` |
| `metube` | Metube | `(none)` | `/version` |
| `audiobookshelf` | Audiobookshelf | `/api` | `/status` |
| `sabnzbd` | DownloadClient | `/api` | `/api, /api/v2` |
| `qbittorrent` | DownloadClient | `/api/v2` | `/api/v2` |
| `plex` | MediaServer | `(none)` | `/identity, /library, /status, /servers` |
| `jellyfin` | MediaServer | `(none)` | `/System, /Items, /Users, /Library, /Sessions` |
| `silo` | MediaServer | `(none)` | `/System/Info/Public, /Items, /UserViews, /Search/Hints, /UserItems/Resume, /Shows, /Sessions` |

## Action Schema Metadata

Each service kind has a registry-derived action schema (it backs the per-service
callables and the `callTool` dispatch path; `flat` mode publishes it as
one MCP tool per service). Clients that understand schema extensions can read these fields instead of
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
| `service_status` | none | yarr:read | no | GET the kind default status path, e.g. Sonarr/Radarr `/api/v3/system/status`, Prowlarr `/api/v1/system/status`, Seerr `/api/v1/status`, Tautulli `/api/v2?cmd=get_server_info`, Bazarr `/api/system/status`, Tracearr `/health`, SABnzbd `/api?mode=version&output=json`, qBittorrent `/api/v2/app/version`, Plex `/identity`, Jellyfin `/System/Info/Public`, Shelfmark `/api/health`, MeTube `/version`, Audiobookshelf `/status`. |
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

The kinds listed below use generated operations from their OpenAPI specs (`cargo xtask gen-openapi` →
`src/openapi/generated/`). Every supported spec operation becomes a per-service callable
(`sonarr.get_series()`, `radarr.post_movie({ body })`) dispatched via the `op`
action; unsupported rows are explicitly omitted below. Some providers also expose
portable curated player commands. Discover operations
with `codemode.search(query)` and inspect signatures / response types with
`codemode.describe(path)`. Direct local CLI scripts use the operator's local
trust boundary. MCP Code Mode re-authorizes every inner operation and requires
confirmation for destructive operations (including classified destructive non-DELETE routes).
The default policy fails closed if the connected client cannot confirm; explicitly
configured trusted-server policy can disable these prompts.

| Kind | Supported callables | Explicitly omitted operations |
|---|---:|---|
| `sonarr` | 234 | `get_by_path` (`GET /`): path parameter `path` has no matching placeholder<br>`get_loggedout` (`GET /loggedout`): browser or identity provider flow<br>`get_login_sso` (`GET /login/sso`): browser or identity provider flow<br>`post_logout_backchannel` (`POST /logout/backchannel`): browser or identity provider flow<br>`post_reset_password` (`POST /reset-password`): browser or identity provider flow<br>`post_reset_password_request` (`POST /reset-password/request`): browser or identity provider flow |
| `radarr` | 236 | `get_by_path` (`GET /`): path parameter `path` has no matching placeholder<br>`get_loggedout` (`GET /loggedout`): browser or identity provider flow<br>`get_login_sso` (`GET /login/sso`): browser or identity provider flow<br>`post_logout_backchannel` (`POST /logout/backchannel`): browser or identity provider flow |
| `prowlarr` | 127 | `get_by_path` (`GET /`): path parameter `path` has no matching placeholder |
| `seerr` | 217 | none |
| `plex` | 341 | `accept_invite` (`PUT /api/invites/requests/{inviteId}`): alternate server (not local PMS)<br>`add_to_watchlist` (`POST /actions/addToWatchlist`): alternate server (not local PMS)<br>`add_user_webhook` (`POST /api/v2/user/webhooks`): alternate server (not local PMS)<br>`add_webhook` (`POST /webhooks`): alternate server (not local PMS)<br>`browse_filesystem` (`GET /services/browse`): server files outside media scope<br>`browse_filesystem_path` (`GET /services/browse/{base64path}`): server files outside media scope<br>`change_password` (`POST /users/password`): alternate server (not local PMS)<br>`claim_server` (`POST /myplex/claim`): Plex account management<br>`create_home_user` (`POST /home/users`): alternate server (not local PMS)<br>`create_legacy_pin` (`POST /pins.xml`): alternate server (not local PMS)<br>`create_o_auth_pin` (`POST /pins`): alternate server (not local PMS)<br>`delete_home_user` (`DELETE /home/users/{userId}`): alternate server (not local PMS)<br>`download_database_diagnostics` (`GET /diagnostics/databases`): server files outside media scope<br>`download_log_bundle` (`GET /diagnostics/logs`): server files outside media scope<br>`empty_trash_get` (`GET /library/sections/{sectionId}/emptyTrash`): GET can modify the library<br>`empty_trash_post` (`POST /library/sections/{sectionId}/emptyTrash`): use the existing PUT operation<br>`exchange_jwt_token` (`POST /auth/token`): alternate server (not local PMS)<br>`get_account_json` (`GET /users/account.json`): alternate server (not local PMS)<br>`get_account_xml` (`GET /users/account`): alternate server (not local PMS)<br>`get_auth_keys` (`GET /auth/keys`): alternate server (not local PMS)<br>`get_auth_nonce` (`GET /auth/nonce`): alternate server (not local PMS)<br>`get_claim_token` (`GET /claim/token.json`): alternate server (not local PMS)<br>`get_cloud_server` (`GET /cloud_server`): alternate server (not local PMS)<br>`get_features` (`GET /features`): alternate server (not local PMS)<br>`get_friends` (`GET /friends`): alternate server (not local PMS)<br>`get_geo_ip` (`GET /geoip`): alternate server (not local PMS)<br>`get_home` (`GET /home`): alternate server (not local PMS)<br>`get_home_users` (`GET /home/users`): alternate server (not local PMS)<br>`get_ip` (`GET /ip`): alternate server (not local PMS)<br>`get_legacy_resources` (`GET /api/resources`): alternate server (not local PMS)<br>`get_legacy_users` (`GET /api/users/`): alternate server (not local PMS)<br>`get_my_plex_account` (`GET /myplex/account`): Plex account management<br>`get_o_auth_pin` (`GET /pins/{pinId}`): alternate server (not local PMS)<br>`get_plex_downloads` (`GET /downloads/{channel}.json`): alternate server (not local PMS)<br>`get_progress` (`GET /:/progress`): GET can modify the library<br>`get_server_access_tokens` (`GET /server/access_tokens`): alternate server (not local PMS)<br>`get_server_details` (`GET /servers/{machineId}`): alternate server (not local PMS)<br>`get_server_resources` (`GET /resources`): alternate server (not local PMS)<br>`get_server_user_features` (`GET /server/users/features`): alternate server (not local PMS)<br>`get_token_details` (`GET /user`): alternate server (not local PMS)<br>`get_user_opt_outs` (`GET /user/{uuid}/settings/opt_outs`): alternate server (not local PMS)<br>`get_user_server` (`GET /server`): alternate server (not local PMS)<br>`get_user_webhooks` (`GET /api/v2/user/webhooks`): alternate server (not local PMS)<br>`get_users` (`GET /users`): alternate server (not local PMS)<br>`get_watchlist` (`GET /library/sections/watchlist/all`): alternate server (not local PMS)<br>`get_webhooks` (`GET /webhooks`): alternate server (not local PMS)<br>`get_websocket_notifications` (`GET /:/websockets/notifications`): requires a websocket<br>`link_o_auth_pin` (`PUT /pins/link`): alternate server (not local PMS)<br>`match_section_items` (`GET /library/sections/{sectionId}/match`): GET can modify the library<br>`optimize_library` (`GET /library/optimize`): GET can modify the library<br>`optimize_section` (`GET /library/sections/{sectionId}/optimize`): GET can modify the library<br>`ping` (`GET /ping`): alternate server (not local PMS)<br>`post_users_sign_in_data` (`POST /users/signin`): alternate server (not local PMS)<br>`refresh_section_get` (`GET /library/sections/{sectionId}/refresh`): GET can modify the library<br>`register_device_jwk` (`POST /auth/jwk`): alternate server (not local PMS)<br>`remove_from_watchlist` (`POST /actions/removeFromWatchlist`): alternate server (not local PMS)<br>`remove_share` (`DELETE /sharings/{userId}`): alternate server (not local PMS)<br>`search_discover` (`GET /library/search`): alternate server (not local PMS)<br>`share_server` (`POST /shared_servers`): alternate server (not local PMS)<br>`share_server_legacy` (`POST /servers/{machineId}/shared_servers`): alternate server (not local PMS)<br>`sign_out` (`DELETE /users/signout`): alternate server (not local PMS)<br>`switch_home_user` (`POST /home/users/{id}/switch`): alternate server (not local PMS)<br>`unmatch_section_items` (`GET /library/sections/{sectionId}/unmatch`): GET can modify the library<br>`update_home_user` (`PUT /home/users/{userId}`): alternate server (not local PMS)<br>`update_restricted_user` (`PUT /home/users/restricted/{userId}`): alternate server (not local PMS)<br>`update_share` (`PUT /sharings/{userId}`): alternate server (not local PMS)<br>`update_view_state_sync` (`PUT /user/view_state_sync`): alternate server (not local PMS) |
| `jellyfin` | 346 | none |
| `silo` | 12 | none |

Omitted rows are not callable through `op`. Reasons include unsupported serialization, alternate server scope, browser identity flows, and reviewed operation safety. An omission does not establish that passthrough is safe.


## Tautulli Actions

Tools: tautulli.

| Action | Supported kinds | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|---|
| `stats_activity` | tautulli | none | yarr:read | no | tautulli: `GET /api/v2?cmd=get_activity` |  |
| `stats_history` | tautulli | optional `start`, optional `length`, optional `user` | yarr:read | no | tautulli: `GET /api/v2?cmd=get_history[&start=&length=&user=]` |  |
| `stats_users` | tautulli | none | yarr:read | no | tautulli: `GET /api/v2?cmd=get_users` | Returns ID, username and active/archive flags, not play counts. |
| `stats_libraries` | tautulli | none | yarr:read | no | tautulli: `GET /api/v2?cmd=get_library_names` | Returns section ID, name, type and archive flag, not analytics. |
| `stats_refresh_libraries` | tautulli | none | yarr:write | yes | tautulli: `GET /api/v2?cmd=refresh_libraries_list` | Runs immediately (not destructive). |
| `stats_refresh_users` | tautulli | none | yarr:write | yes | tautulli: `GET /api/v2?cmd=refresh_users_list` | Runs immediately (not destructive). |
| `stats_delete_image_cache` | tautulli | none | yarr:write | yes | tautulli: `GET /api/v2?cmd=delete_image_cache` | Runs immediately; destructive, so MCP elicits the connected client for confirmation before dispatch. |

## Download Client Actions

Tools: metube, sabnzbd, qbittorrent.

| Action | Supported kinds | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|---|
| `download_queue` | metube, sabnzbd, qbittorrent | none | yarr:read | no | sabnzbd: `GET /api?mode=queue&output=json` | qBittorrent uses `GET /api/v2/torrents/info`. MeTube uses `GET /history` (queue and pending only). |
| `download_history` | sabnzbd | optional `start`, optional `limit`, optional `failed_only` | yarr:read | no | sabnzbd: `GET /api?mode=history&output=json` | SABnzbd only. `yarr sabnzbd history --start 0 --limit 50 --failed-only`. Returns slim slots including storage and failure reason; limit 1–500. |
| `download_add` | metube, sabnzbd, qbittorrent | `url` | yarr:write | yes | sabnzbd: `GET /api?mode=addurl&name=<url>&output=json` | qBittorrent uses form `POST /api/v2/torrents/add` with `urls=<url>`. MeTube uses `POST /add` for authorized YouTube URLs. Runs immediately. |
| `download_pause` | sabnzbd, qbittorrent | optional `id`, optional `hash` | yarr:write | yes | sabnzbd: one: `GET /api?mode=queue&name=pause&value=<id>&output=json`; all: `GET /api?mode=pause&output=json` | qBittorrent uses form `POST /api/v2/torrents/stop` with `hashes=<hash-or-all>`. MeTube pause is unsupported. Runs immediately. |
| `download_resume` | metube, sabnzbd, qbittorrent | optional `id`, optional `hash` | yarr:write | yes | sabnzbd: one: `GET /api?mode=queue&name=resume&value=<id>&output=json`; all: `GET /api?mode=resume&output=json` | qBittorrent uses form `POST /api/v2/torrents/start` with `hashes=<hash-or-all>`. MeTube checks `GET /history` and uses `POST /start` for one exact pending item. Runs immediately. |
| `download_remove` | metube, sabnzbd, qbittorrent | optional `id`, optional `hash`, optional `delete_files` | yarr:write | yes | sabnzbd: `GET /api?mode=queue&name=delete&value=<id>[&del_files=1]&output=json` | SABnzbd requires explicit IDs, not `all`. If not all requested IDs are confirmed, inspect the queue before retrying. qBittorrent uses form `POST /api/v2/torrents/delete` with `hashes=<hash>` and `deleteFiles={true\|false}`. MeTube checks `GET /history` and cancels one queue or pending item via `POST /delete`; completed history and file deletion are not supported by the portable action. Runs immediately; destructive, so MCP elicits the connected client for confirmation before dispatch. |

## Bazarr Subtitle Actions

Tools: bazarr.

| Action | Supported kinds | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|---|
| `subtitles_status` | bazarr | none | yarr:read | no | bazarr: `GET /api/system/status` |  |
| `subtitles_movies` | bazarr | optional `start`, optional `length` | yarr:read | no | bazarr: `GET /api/movies[?start=&length=]` |  |
| `subtitles_episodes` | bazarr | optional `series_ids`, optional `episode_ids` | yarr:read | no | bazarr: `GET /api/episodes` with repeated `seriesid[]` or `episodeid[]` | Exactly one selector. Positive Sonarr IDs, not pagination. CLI: `yarr bazarr episodes --series-id 42` or repeat `--episode-id`. Code Mode: `bazarr.subtitles_episodes({episode_ids:[3,4]})`. |
| `subtitles_wanted_episodes` | bazarr | optional `start`, optional `length` | yarr:read | no | bazarr: `GET /api/episodes/wanted[?start=&length=]` |  |
| `subtitles_wanted_movies` | bazarr | optional `start`, optional `length` | yarr:read | no | bazarr: `GET /api/movies/wanted[?start=&length=]` |  |
| `subtitles_providers` | bazarr | none | yarr:read | no | bazarr: `GET /api/providers` |  |
| `subtitles_languages` | bazarr | none | yarr:read | no | bazarr: `GET /api/system/languages` |  |

## Tracearr Actions

Tools: tracearr.

| Action | Supported kinds | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|---|
| `trace_v2_servers` | tracearr | none | yarr:read | no | tracearr: `GET /api/v2/public/servers` | List monitored servers. |
| `trace_v2_libraries` | tracearr | none | yarr:read | no | tracearr: `GET /api/v2/public/libraries` | List indexed libraries. |
| `trace_v2_streams` | tracearr | optional `server_id`, optional `summary` | yarr:read | no | tracearr: `GET /api/v2/public/streams` | Active streams, optionally summary only. |
| `trace_v2_violations` | tracearr | optional `cursor`, optional `page_size`, optional `server_id`, optional `user_id`, optional `server_user_id`, optional `rule_id`, optional `severity`, optional `acknowledged`, optional `since`, optional `until` | yarr:read | no | tracearr: `GET /api/v2/public/violations` | Violations by server, user, rule, severity or time. |
| `trace_v2_violation` | tracearr | `id` | yarr:read | no | tracearr: `GET /api/v2/public/violations/{id}` | Violation details by UUID. |
| `trace_v2_history` | tracearr | optional `cursor`, optional `page_size`, optional `user_id`, optional `server_id`, optional `media_id`, optional `rating_key`, optional `imdb_id`, optional `tmdb_id`, optional `tvdb_id`, optional `media_type`, optional `watched`, optional `since`, optional `until` | yarr:read | no | tracearr: `GET /api/v2/public/history` | Session history by user, server, media or time. |
| `trace_v2_users` | tracearr | optional `cursor`, optional `page_size`, optional `include_removed` | yarr:read | no | tracearr: `GET /api/v2/public/users` | List identities, optionally including removed accounts. |
| `trace_v2_user` | tracearr | `id` | yarr:read | no | tracearr: `GET /api/v2/public/users/{id}` | User details by identity UUID. |
| `trace_v2_user_stats` | tracearr | `id` | yarr:read | no | tracearr: `GET /api/v2/public/users/{id}/stats` | Playback stats by identity UUID. |
| `trace_v2_user_history` | tracearr | `id`, optional `cursor`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v2/public/users/{id}/history` | Playback history by identity UUID. |
| `trace_v2_media` | tracearr | `ref` | yarr:read | no | tracearr: `GET /api/v2/public/media/{ref}` | Media details by UUID or provider ref (movie:tmdb:584). |
| `trace_v2_media_children` | tracearr | `ref` | yarr:read | no | tracearr: `GET /api/v2/public/media/{ref}/children` | Children by media UUID or provider ref. |
| `trace_v2_media_stats` | tracearr | `ref` | yarr:read | no | tracearr: `GET /api/v2/public/media/{ref}/stats` | Playback totals by media UUID or provider ref. |
| `trace_v2_media_history` | tracearr | `ref`, optional `cursor`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v2/public/media/{ref}/history` | Playback history by media UUID or provider ref. |
| `trace_v2_media_watchers` | tracearr | `ref`, optional `window`, optional `server_id` | yarr:read | no | tracearr: `GET /api/v2/public/media/{ref}/watchers` | Watchers by media ref; window all_time, last_7 or last_30. |
| `trace_v2_recently_added` | tracearr | optional `cursor`, optional `page_size`, optional `server_id`, optional `library_id`, optional `media_type`, optional `include_removed` | yarr:read | no | tracearr: `GET /api/v2/public/recently-added` | Recent additions, optionally including removed records. |
| `trace_v2_watched_media` | tracearr | `media_type`, optional `user_id`, optional `server_id`, optional `min_state`, optional `cursor`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v2/public/watched-media` | Watched movie, show or episode rollups; min_state watched or partial. |
| `trace_v2_top_media` | tracearr | `media_type`, optional `days`, optional `server_id`, optional `sort`, optional `cursor`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v2/public/top-media` | Top movie or show rankings by plays, watch_time or viewers (1–365 days). |
| `trace_health` | tracearr | none | yarr:read | no | tracearr: `GET /api/v1/public/health` |  |
| `trace_stats` | tracearr | none | yarr:read | no | tracearr: `GET /api/v1/public/stats` |  |
| `trace_today` | tracearr | optional `timezone` | yarr:read | no | tracearr: `GET /api/v1/public/stats/today[?timezone=]` |  |
| `trace_activity` | tracearr | optional `period` | yarr:read | no | tracearr: `GET /api/v1/public/activity[?period=]` |  |
| `trace_streams` | tracearr | optional `summary` | yarr:read | no | tracearr: `GET /api/v1/public/streams[?summary=true]` |  |
| `trace_users` | tracearr | optional `page`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v1/public/users[?page=&pageSize=]` |  |
| `trace_violations` | tracearr | optional `page`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v1/public/violations[?page=&pageSize=]` |  |
| `trace_history` | tracearr | optional `page`, optional `page_size` | yarr:read | no | tracearr: `GET /api/v1/public/history[?page=&pageSize=]` |  |
| `trace_terminate_stream` | tracearr | `id`, optional `reason` | yarr:write | yes | tracearr: `POST /api/v1/public/streams/{id}/terminate` | Optional JSON `reason`; destructive, so MCP elicits the connected client for confirmation before dispatch. |

## Shelfmark Actions

Tools: shelfmark.

| Action | Supported kinds | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|---|
| `shelfmark_stats` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/stats` |  |
| `shelfmark_queue` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/status` |  |
| `shelfmark_active` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/downloads/active` |  |
| `shelfmark_providers` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/metadata/providers` |  |
| `shelfmark_search` | shelfmark | `query`, optional `provider`, optional `content_type`, optional `limit`, optional `page` | yarr:read | no | shelfmark: `GET /api/metadata/search` |  |
| `shelfmark_requests` | shelfmark | optional `limit`, optional `offset`, optional `status` | yarr:read | no | shelfmark: `GET /api/requests` |  |
| `shelfmark_add_request` | shelfmark | `title`, `author`, `provider`, `provider_id`, `content_type`, optional `source`, optional `note` | yarr:write | yes | shelfmark: `POST /api/requests` | Upstream request policy applies. |
| `shelfmark_cancel` | shelfmark | `id` | yarr:write | yes | shelfmark: `DELETE /api/download/{id}/cancel` | Cancels a specific queue task. |
| `shelfmark_health` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/health` |  |
| `shelfmark_config` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/config` | Non-secret projection. |
| `shelfmark_metadata_config` | shelfmark | optional `provider`, optional `content_type` | yarr:read | no | shelfmark: `GET /api/metadata/config` |  |
| `shelfmark_field_options` | shelfmark | `field`, optional `provider`, optional `content_type`, optional `query` | yarr:read | no | shelfmark: `GET /api/metadata/field-options` |  |
| `shelfmark_book` | shelfmark | `provider`, `book_id` | yarr:read | no | shelfmark: `GET /api/metadata/book/{provider}/{book_id}` |  |
| `shelfmark_book_targets` | shelfmark | `provider`, `book_id` | yarr:read | no | shelfmark: `GET /api/metadata/book/{provider}/{book_id}/targets` |  |
| `shelfmark_book_targets_batch` | shelfmark | `provider`, `book_ids` | yarr:read | no | shelfmark: `POST /api/metadata/book/{provider}/targets/batch` | Read-only lookup via POST. |
| `shelfmark_book_target_set` | shelfmark | `provider`, `book_id`, `target`, `selected` | yarr:write | yes | shelfmark: `PUT /api/metadata/book/{provider}/{book_id}/targets` |  |
| `shelfmark_queue_order` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/queue/order` |  |
| `shelfmark_retry` | shelfmark | `id` | yarr:write | yes | shelfmark: `POST /api/download/{id}/retry` |  |
| `shelfmark_priority` | shelfmark | `id`, `priority` | yarr:write | yes | shelfmark: `PUT /api/queue/{id}/priority` |  |
| `shelfmark_reorder` | shelfmark | `task_ids`, `priorities` | yarr:write | yes | shelfmark: `POST /api/queue/reorder` |  |
| `shelfmark_activity` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/activity/snapshot` |  |
| `shelfmark_history` | shelfmark | optional `limit`, optional `offset` | yarr:read | no | shelfmark: `GET /api/activity/history` |  |
| `shelfmark_dismiss` | shelfmark | `item_key` | yarr:write | yes | shelfmark: `POST /api/activity/dismiss` |  |
| `shelfmark_dismiss_many` | shelfmark | `item_keys` | yarr:write | yes | shelfmark: `POST /api/activity/dismiss-many` |  |
| `shelfmark_clear_history` | shelfmark | none | yarr:write | yes | shelfmark: `DELETE /api/activity/history` |  |
| `shelfmark_request_policy` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/request-policy` |  |
| `shelfmark_cancel_request` | shelfmark | `request_id` | yarr:write | yes | shelfmark: `DELETE /api/requests/{request_id}` |  |
| `shelfmark_request_counts` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/admin/requests/count` | Requires upstream admin privileges. |
| `shelfmark_release_sources` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/release-sources` |  |
| `shelfmark_releases` | shelfmark | `provider`, `book_id`, optional `source`, optional `title`, optional `author`, optional `content_type`, optional `languages`, optional `expand_search`, optional `indexers` | yarr:read | no | shelfmark: `GET /api/releases` |  |
| `shelfmark_source_record` | shelfmark | `source`, `record_id` | yarr:read | no | shelfmark: `GET /api/release-sources/{source}/records/{record_id}` |  |
| `shelfmark_release_inspect` | shelfmark | `source`, `source_id`, optional `title`, optional `author`, optional `content_type` | yarr:read | no | shelfmark: `POST /api/releases/inspect` |  |
| `shelfmark_download_release` | shelfmark | `source`, `source_id`, `title`, `content_type`, optional `author`, optional `format`, optional `priority` | yarr:write | yes | shelfmark: `POST /api/releases/download` |  |
| `shelfmark_cross_format` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/admin/library/cross-format` |  |
| `shelfmark_cross_format_tags_preview` | shelfmark | none | yarr:read | no | shelfmark: `POST /api/admin/library/cross-format/audiobookshelf-tags` | Preview only. |
| `shelfmark_cross_format_tags_apply` | shelfmark | none | yarr:write | yes | shelfmark: `POST /api/admin/library/cross-format/audiobookshelf-tags` | Apply mode. |
| `shelfmark_series_gaps` | shelfmark | none | yarr:read | no | shelfmark: `GET /api/admin/series-gaps` |  |
| `shelfmark_batch_requests` | shelfmark | `provider`, `content_type`, `provider_ids`, `titles`, `authors` | yarr:write | yes | shelfmark: `POST /api/requests/batch` |  |
| `shelfmark_admin_requests` | shelfmark | optional `limit`, optional `offset`, optional `status` | yarr:write | no | shelfmark: `GET /api/admin/requests` |  |
| `shelfmark_approve_request` | shelfmark | `request_id` | yarr:write | yes | shelfmark: `POST /api/admin/requests/{request_id}/fulfil` |  |
| `shelfmark_reject_request` | shelfmark | `request_id` | yarr:write | yes | shelfmark: `POST /api/admin/requests/{request_id}/reject` |  |
| `shelfmark_reopen_request` | shelfmark | `request_id` | yarr:write | yes | shelfmark: `POST /api/admin/requests/{request_id}/reopen` |  |
| `shelfmark_series_gap_requests` | shelfmark | `series_id`, `provider_ids`, `content_type` | yarr:write | yes | shelfmark: `POST /api/admin/series-gaps/requests` |  |

## MeTube Actions

Tools: metube.

| Action | Supported kinds | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|---|
| `metube_history` | metube | none | yarr:read | no | metube: `GET /history` |  |
| `metube_formats` | metube | none | yarr:read | no | metube: `GET /formats` |  |
| `metube_presets` | metube | none | yarr:read | no | metube: `GET /presets` |  |
| `metube_subscriptions` | metube | none | yarr:read | no | metube: `GET /subscriptions` |  |
| `metube_add` | metube | `url`, optional `download_type`, optional `format`, optional `quality`, optional `pending` | yarr:write | yes | metube: `POST /add` | Uses configured destination; optional pending queueing. |
| `metube_start` | metube | `id` | yarr:write | yes | metube: `POST /start` | Pending item by exact ID. |
| `metube_cancel` | metube | `id` | yarr:write | yes | metube: `POST /delete` | Queue cancellation. |
| `metube_clear` | metube | `id` | yarr:write | yes | metube: `POST /delete` | Completed history; upstream file-deletion settings may apply. |

## Audiobookshelf Actions

Tools: audiobookshelf.

| Action | Supported kinds | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|---|
| `abs_libraries` | audiobookshelf | none | yarr:read | no | audiobookshelf: `GET /api/libraries` |  |
| `abs_items` | audiobookshelf | `library_id`, optional `limit`, optional `page` | yarr:read | no | audiobookshelf: `GET /api/libraries/{id}/items` |  |
| `abs_search` | audiobookshelf | `library_id`, `query`, optional `limit` | yarr:read | no | audiobookshelf: `GET /api/libraries/{id}/search` |  |
| `abs_item` | audiobookshelf | `id`, optional `episode_id` | yarr:read | no | audiobookshelf: `GET /api/items/{id}` |  |
| `abs_in_progress` | audiobookshelf | optional `limit` | yarr:read | no | audiobookshelf: `GET /api/me/items-in-progress` |  |
| `abs_progress` | audiobookshelf | `id`, optional `episode_id` | yarr:read | no | audiobookshelf: `GET /api/me/progress/{id}[/{episode}]` |  |
| `abs_set_progress` | audiobookshelf | `id`, `position_seconds`, `duration_seconds`, optional `episode_id` | yarr:write | yes | audiobookshelf: `PATCH /api/me/progress/{id}[/{episode}]` | Current authenticated user only; integer seconds. |

## Portable Player Actions

Tools: audiobookshelf, plex, jellyfin, silo.

| Action | Supported kinds | Params | Scope | Mutates | Upstream call | Notes |
|---|---|---|---:|---|---|---|
| `player_capabilities` | audiobookshelf, plex, jellyfin, silo | none | yarr:read | no | No upstream request | Reports supported operations, not a live connectivity probe. |
| `player_libraries` | audiobookshelf, plex, jellyfin, silo | none | yarr:read | no | `GET /library/sections/all` (Plex); `GET /UserViews` (Jellyfin-compatible); `GET /api/libraries` (Audiobookshelf) |  |
| `player_search` | audiobookshelf, plex, jellyfin, silo | `library_id`, `query`, optional `limit` | yarr:read | no | `GET /hubs/search` (Plex); `GET /Items` (Jellyfin-compatible); `GET /api/libraries/{id}/search` (Audiobookshelf) |  |
| `player_item` | audiobookshelf, plex, jellyfin, silo | `id` | yarr:read | no | `GET /library/metadata/{id}` (Plex); `GET /Items/{id}` (Jellyfin-compatible); `GET /api/items/{id}` (Audiobookshelf) |  |
| `player_progress` | audiobookshelf, plex, jellyfin, silo | `id`, optional `episode_id` | yarr:read | no | `GET item metadata` (Plex and Jellyfin-compatible); `GET /api/me/progress/{id}[/{episode}]` (Audiobookshelf) | Normalized stored progress in seconds. |
| `player_set_progress` | audiobookshelf, jellyfin | `id`, `position_seconds`, `duration_seconds`, optional `episode_id` | yarr:write | yes | `POST /UserItems/{id}/UserData` (Jellyfin); `PATCH /api/me/progress/{id}[/{episode}]` (Audiobookshelf) | Jellyfin validates current user and server item duration first. Not active playback control. |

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
| Shelfmark | `stats`, `queue`, `active`, `providers`, `search`, `requests`, `cancel`, `add-request`, `health`, `config`, `metadata-config`, `field-options`, `book`, `book-targets`, `book-targets-batch`, `book-target-set`, `queue-order`, `retry`, `priority`, `reorder`, `activity`, `history`, `dismiss`, `dismiss-many`, `clear-history`, `request-policy`, `cancel-request`, `request-counts`, `release-sources`, `releases`, `source-record`, `release-inspect`, `download-release`, `cross-format`, `cross-format-tags-preview`, `cross-format-tags-apply`, `series-gaps`, `batch-requests`, `admin-requests`, `approve-request`, `reject-request`, `reopen-request`, `series-gap-requests` |
| Metube | `history`, `formats`, `presets`, `subscriptions`, `enqueue`, `start`, `cancel`, `clear` |
| MediaServer | `player-capabilities`, `player-libraries`, `player-search`, `player-item`, `player-progress`, `player-set-progress` |
| Audiobookshelf | `libraries`, `items`, `search`, `item`, `in-progress`, `progress`, `set-progress` |
