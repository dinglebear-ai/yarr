---
title: "Shelfmark v1.9.2 API coverage"
created: 2027-01-01
updated: 2027-01-01
---

# Shelfmark v1.9.2 API coverage

Pinned upstream source: [calibrain/shelfmark v1.9.2](https://github.com/calibrain/shelfmark/tree/v1.9.2/shelfmark/core). This inventory enumerates registered Flask route/method pairs (including conditional debug routes and the frontend routes), not undocumented WebSocket message handlers.

Yarr exposes **42 of 78 HTTP API route/method pairs** (43 curated actions; a single cross-format tag route has separate fixed preview and apply commands). Configured health also works through the generic `service_status` action. The remaining routes are excluded deliberately; this is not unrestricted passthrough.

## Authentication and usage

- Shelfmark authenticates using `X-Api-Key` from `YARR_SHELFMARK_API_KEY`. Upstream read-only keys permit dashboard stats only; other calls require normal admin key/session support. No credentials, user identity overrides or arbitrary HTTP paths may be supplied by callers.
- Yarr read/write action scopes are enforced independently. Destructive cancellations, history clearing, and tag reconciliation use the configured MCP confirmation policy.
- Release inspection and download accept **opaque source IDs only**, not arbitrary URLs or paths, credentials, request identity overrides, output paths or raw provider-specific payloads. Some source providers require additional fields; those sources may reject these minimal typed requests. Obtain metadata and release identifiers from configured, authorized providers. No client-side URL fetching or content retrieval is implemented here.
- The raw generic passthrough remains limited to `/api/health` and `/api/stats`. The wider upstream API includes a mutating GET restart endpoint.
- Responses strip known credential keys and direct download URLs/extra metadata. The frontend config projection omits library URL settings.
- Pagination for request/history reads is bounded to 100 rows per call. Metadata search supports page/limit. Batch membership, queue priority, and dismiss commands accept up to 50 entries; CLI passes arrays as JSON strings and booleans explicitly (e.g. `--selected true`).
- Admin-only aggregate request counts and library reports/tag sync retain upstream admin authorization. Administrative request listing requires Yarr write scope and returns an allowlisted book/request projection; request actions require write scope and retain upstream authorization. Reject is destructive. Manual approval uses the upstream fulfil route with manual_approval=true: a request without a preselected release is marked fulfilled without queueing a download; an existing preselected release can be queued by Shelfmark. No custom release payload is forwarded. Requests requiring an existing database user identity may receive 403 with API-key authentication, depending on upstream configuration. Batch and selected series volume requests are limited to 50, require matching IDs/metadata, and never accept user identity overrides. Batch results may be partial if a later submission fails; check queue and request history before retrying. Series gaps are assigned by Shelfmark to its configured request owner, not by Yarr.

## Curated action catalog

| Action | Scope | Required (besides service) | Optional |
|---|---|---|---|
| `shelfmark_health` | read | — | — |
| `shelfmark_config` | read | — | — |
| `shelfmark_metadata_config` | read | — | provider, content_type |
| `shelfmark_field_options` | read | field | provider, content_type, query |
| `shelfmark_book` | read | provider, book_id | — |
| `shelfmark_book_targets` | read | provider, book_id | — |
| `shelfmark_book_targets_batch` | read | provider, book_ids | — |
| `shelfmark_book_target_set` | write | provider, book_id, target, selected | — |
| `shelfmark_queue_order` | read | — | — |
| `shelfmark_retry` | write | id | — |
| `shelfmark_priority` | write | id, priority | — |
| `shelfmark_reorder` | write | task_ids, priorities | — |
| `shelfmark_activity` | read | — | — |
| `shelfmark_history` | read | — | limit, offset |
| `shelfmark_dismiss` | write | item_key | — |
| `shelfmark_dismiss_many` | write | item_keys | — |
| `shelfmark_clear_history` | destructive | — | — |
| `shelfmark_request_policy` | read | — | — |
| `shelfmark_cancel_request` | destructive | request_id | — |
| `shelfmark_request_counts` | read | — | — |
| `shelfmark_release_sources` | read | — | — |
| `shelfmark_releases` | read | provider, book_id | source, title, author, content_type, languages, expand_search, indexers |
| `shelfmark_source_record` | read | source, record_id | — |
| `shelfmark_release_inspect` | read | source, source_id | title, author, content_type |
| `shelfmark_download_release` | write | source, source_id, title, content_type | author, format, priority |
| `shelfmark_cross_format` | read | — | — |
| `shelfmark_cross_format_tags_preview` | read | — | — |
| `shelfmark_cross_format_tags_apply` | destructive | — | — |
| `shelfmark_series_gaps` | read | — | — |
| `shelfmark_batch_requests` | write | provider, content_type, provider_ids, titles, authors | — |
| `shelfmark_admin_requests` | write | — | limit, offset, status |
| `shelfmark_approve_request` | write | request_id | — |
| `shelfmark_reject_request` | destructive | request_id | — |
| `shelfmark_reopen_request` | write | request_id | — |
| `shelfmark_series_gap_requests` | write | series_id, provider_ids, content_type | — |

The existing stats, queue, active, providers, metadata search, request list, add book request, and cancel download operations remain supported.

## Upstream route matrix

| Module | Method | Route | Coverage or reason excluded |
|---|---|---|---|
| [activity_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/activity_routes.py) | GET | `/api/activity/snapshot` | shelfmark_activity |
| [activity_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/activity_routes.py) | POST | `/api/activity/dismiss` | shelfmark_dismiss |
| [activity_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/activity_routes.py) | POST | `/api/activity/dismiss-many` | shelfmark_dismiss_many |
| [activity_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/activity_routes.py) | GET | `/api/activity/history` | shelfmark_history |
| [activity_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/activity_routes.py) | DELETE | `/api/activity/history` | shelfmark_clear_history |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | GET | `/api/admin/users` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | POST | `/api/admin/users` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | GET | `/api/admin/users/<int:user_id>` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | PUT | `/api/admin/users/<int:user_id>` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | POST | `/api/admin/users/sync-cwa` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | DELETE | `/api/admin/users/<int:user_id>` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/download-defaults` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/booklore-options` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/users/<int:user_id>/delivery-preferences` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/users/<int:user_id>/search-preferences` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/users/<int:user_id>/notification-preferences` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | POST | `/api/admin/users/<int:user_id>/notification-preferences/test` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/settings/overrides-summary` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/users/<int:user_id>/effective-settings` | Not exposed — Sensitive user/account/admin configuration or notification action; not exposed. |
| [auth_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/auth_routes.py) | POST | `/api/auth/login` | Not exposed — Login, logout, identity/session or OIDC flow; upstream credentials configured out-of-band. |
| [auth_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/auth_routes.py) | POST | `/api/auth/logout` | Not exposed — Login, logout, identity/session or OIDC flow; upstream credentials configured out-of-band. |
| [auth_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/auth_routes.py) | GET | `/api/auth/check` | Not exposed — Login, logout, identity/session or OIDC flow; upstream credentials configured out-of-band. |
| [cross_format_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/cross_format_routes.py) | GET | `/api/admin/library/cross-format` | shelfmark_cross_format |
| [cross_format_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/cross_format_routes.py) | POST | `/api/admin/library/cross-format/audiobookshelf-tags` | shelfmark_cross_format_tags_preview / shelfmark_cross_format_tags_apply |
| [metadata_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/metadata_routes.py) | GET | `/api/metadata/providers` | shelfmark_providers |
| [metadata_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/metadata_routes.py) | GET | `/api/metadata/config` | shelfmark_metadata_config |
| [metadata_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/metadata_routes.py) | GET | `/api/metadata/search` | shelfmark_search |
| [metadata_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/metadata_routes.py) | GET | `/api/metadata/field-options` | shelfmark_field_options |
| [metadata_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/metadata_routes.py) | GET | `/api/metadata/book/<provider>/<book_id>` | shelfmark_book |
| [metadata_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/metadata_routes.py) | GET | `/api/metadata/book/<provider>/<book_id>/targets` | shelfmark_book_targets |
| [metadata_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/metadata_routes.py) | POST | `/api/metadata/book/<provider>/targets/batch` | shelfmark_book_targets_batch |
| [metadata_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/metadata_routes.py) | PUT | `/api/metadata/book/<provider>/<book_id>/targets` | shelfmark_book_target_set |
| [oidc_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/oidc_routes.py) | GET | `/api/auth/oidc/login` | Not exposed — Login, logout, identity/session or OIDC flow; upstream credentials configured out-of-band. |
| [oidc_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/oidc_routes.py) | GET | `/api/auth/oidc/callback` | Not exposed — Login, logout, identity/session or OIDC flow; upstream credentials configured out-of-band. |
| [onboarding_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/onboarding_routes.py) | GET | `/api/onboarding` | Not exposed — Setup workflow changes auth and instance configuration. |
| [onboarding_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/onboarding_routes.py) | POST | `/api/onboarding` | Not exposed — Setup workflow changes auth and instance configuration. |
| [onboarding_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/onboarding_routes.py) | POST | `/api/onboarding/skip` | Not exposed — Setup workflow changes auth and instance configuration. |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | GET | `/api/status` | shelfmark_queue |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | GET | `/api/localdownload` | Not exposed — Binary delivered files; return metadata only, never retrieve files through this integration. |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | GET | `/api/covers/<cover_id>` | Not exposed — Binary cover proxy accepts caller URL; not exposed. |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | DELETE | `/api/download/<path:book_id>/cancel` | shelfmark_cancel |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | POST | `/api/download/<path:book_id>/retry` | shelfmark_retry |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | PUT | `/api/queue/<path:book_id>/priority` | shelfmark_priority |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | POST | `/api/queue/reorder` | shelfmark_reorder |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | GET | `/api/queue/order` | shelfmark_queue_order |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | GET | `/api/downloads/active` | shelfmark_active |
| [release_inspect_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/release_inspect_routes.py) | POST | `/api/releases/inspect` | shelfmark_release_inspect |
| [release_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/release_routes.py) | POST | `/api/releases/download` | shelfmark_download_release |
| [release_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/release_routes.py) | GET | `/api/releases` | shelfmark_releases |
| [release_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/release_routes.py) | GET | `/api/release-sources` | shelfmark_release_sources |
| [release_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/release_routes.py) | GET | `/api/release-sources/<source_name>/records/<path:record_id>` | shelfmark_source_record |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | GET | `/api/request-policy` | shelfmark_request_policy |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | POST | `/api/requests` | shelfmark_add_request |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | POST | `/api/requests/batch` | shelfmark_batch_requests |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | GET | `/api/requests` | shelfmark_requests |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | DELETE | `/api/requests/<int:request_id>` | shelfmark_cancel_request |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | GET | `/api/admin/requests` | shelfmark_admin_requests |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | GET | `/api/admin/requests/count` | shelfmark_request_counts |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | POST | `/api/admin/requests/<int:request_id>/fulfil` | shelfmark_approve_request (manual approval only) |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | POST | `/api/admin/requests/<int:request_id>/reject` | shelfmark_reject_request |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | GET | `/api/admin/requests/rejected-hidden` | Not exposed — Admin view preferences for other users; omitted. |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | POST | `/api/admin/requests/<int:request_id>/rejected-hidden` | Not exposed — Admin view preference changes; omitted. |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | POST | `/api/admin/requests/<int:request_id>/reopen` | shelfmark_reopen_request |
| [self_user_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/self_user_routes.py) | GET | `/api/users/me/edit-context` | Not exposed — Credential, account settings or notification-send endpoint; not exposed. |
| [self_user_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/self_user_routes.py) | GET | `/api/users/me/secrets/<key>` | Not exposed — Credential, account settings or notification-send endpoint; not exposed. |
| [self_user_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/self_user_routes.py) | POST | `/api/users/me/notification-preferences/test` | Not exposed — Credential, account settings or notification-send endpoint; not exposed. |
| [self_user_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/self_user_routes.py) | PUT | `/api/users/me` | Not exposed — Credential, account settings or notification-send endpoint; not exposed. |
| [series_gap_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/series_gap_routes.py) | GET | `/api/admin/series-gaps` | shelfmark_series_gaps |
| [series_gap_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/series_gap_routes.py) | POST | `/api/admin/series-gaps/requests` | shelfmark_series_gap_requests |
| [settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/settings_routes.py) | GET | `/api/settings` | Not exposed — Instance settings may expose secrets, paths, execution or arbitrary configuration actions. |
| [settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/settings_routes.py) | GET | `/api/settings/<tab_name>` | Not exposed — Instance settings may expose secrets, paths, execution or arbitrary configuration actions. |
| [settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/settings_routes.py) | PUT | `/api/settings/<tab_name>` | Not exposed — Instance settings may expose secrets, paths, execution or arbitrary configuration actions. |
| [settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/settings_routes.py) | POST | `/api/settings/<tab_name>/action/<action_key>` | Not exposed — Instance settings may expose secrets, paths, execution or arbitrary configuration actions. |
| [stats_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/stats_routes.py) | GET | `/api/stats` | shelfmark_stats |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/assets/<path:filename>` | Not exposed — Frontend HTML, asset, favicon or catch-all route; not an API operation. |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/` | Not exposed — Frontend HTML, asset, favicon or catch-all route; not an API operation. |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/theme-init.js` | Not exposed — Frontend HTML, asset, favicon or catch-all route; not an API operation. |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/logo.png` | Not exposed — Frontend HTML, asset, favicon or catch-all route; not an API operation. |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/favicon.ico` | Not exposed — Frontend HTML, asset, favicon or catch-all route; not an API operation. |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/favico<path:_>` | Not exposed — Frontend HTML, asset, favicon or catch-all route; not an API operation. |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/api/config` | shelfmark_config |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/api/health` | shelfmark_health |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/<path:path>` | Not exposed — Frontend HTML, asset, favicon or catch-all route; not an API operation. |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/api/debug` | Not exposed — Diagnostic payload may include internal details or secrets. |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/api/restart` | Not exposed — Mutating GET outside Yarr's safety model. |
