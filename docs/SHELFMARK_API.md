---
title: "Shelfmark"
created: 2027-01-01
updated: 2027-01-02
---

# Shelfmark

[Shelfmark](https://github.com/calibrain/shelfmark) finds and downloads books. Yarr has 43 actions
for it. This page says what they need, and what Yarr leaves out. It is checked against Shelfmark
1.9.2.

```bash
yarr shelfmark search --query "A Christmas Carol"
yarr shelfmark requests
yarr shelfmark queue
```

## Set it up

```bash
YARR_SERVICES=shelfmark
YARR_SHELFMARK_URL=http://192.168.1.5:8084
YARR_SHELFMARK_API_KEY=your-key
```

Use the same key as `SHELFMARK_API_KEY` of your Shelfmark. A key that may only read only shows the
numbers on the dashboard. The other actions need a normal admin key.

## Good to know

- **Some actions ask first:** cancelling a download or a request, rejecting a request, clearing the
  history, and applying tags.
- **A download needs the id** of a result, from `shelfmark_releases`. Yarr doesn't take a web
  address, a folder or another user's name. Some sources need more than an id, and refuse.
- **Lists are short.** You get at most 100 rows of requests or history at a time. Actions that take
  a list take up to 50. On the command line, write a list as JSON and a choice in full, such as
  `--selected true`.
- **Approving a request** marks it as done. If someone had already picked a download for it,
  Shelfmark can add that to the queue.
- **Asking for several books at once** can stop halfway. Look at the queue and the requests before
  you try again. Books missing from a series are asked for by the user that Shelfmark is set to use
  for that.
- **An answer of `403`** can mean that Shelfmark wants a real user for this, and not a key.
- **Keys and download links are left out** of the answers.
- The `api_` actions only reach `/api/health` and `/api/stats`.

## Every action

`service_status` also works. On the command line, leave out `shelfmark_` and use `-` for `_`, such
as `yarr shelfmark add-request`.

| Action | Permission | Needs | Can also take |
|---|---|---|---|
| `shelfmark_stats` | read | | |
| `shelfmark_queue` | read | | |
| `shelfmark_active` | read | | |
| `shelfmark_providers` | read | | |
| `shelfmark_search` | read | query | provider, content_type, limit, page |
| `shelfmark_requests` | read | | limit, offset, status |
| `shelfmark_add_request` | write | title, author, provider, provider_id, content_type | source, note |
| `shelfmark_cancel` | write, asks first | id | |
| `shelfmark_health` | read | | |
| `shelfmark_config` | read | | |
| `shelfmark_metadata_config` | read | | provider, content_type |
| `shelfmark_field_options` | read | field | provider, content_type, query |
| `shelfmark_book` | read | provider, book_id | |
| `shelfmark_book_targets` | read | provider, book_id | |
| `shelfmark_book_targets_batch` | read | provider, book_ids | |
| `shelfmark_book_target_set` | write | provider, book_id, target, selected | |
| `shelfmark_queue_order` | read | | |
| `shelfmark_retry` | write | id | |
| `shelfmark_priority` | write | id, priority | |
| `shelfmark_reorder` | write | task_ids, priorities | |
| `shelfmark_activity` | read | | |
| `shelfmark_history` | read | | limit, offset |
| `shelfmark_dismiss` | write | item_key | |
| `shelfmark_dismiss_many` | write | item_keys | |
| `shelfmark_clear_history` | write, asks first | | |
| `shelfmark_request_policy` | read | | |
| `shelfmark_cancel_request` | write, asks first | request_id | |
| `shelfmark_request_counts` | read | | |
| `shelfmark_release_sources` | read | | |
| `shelfmark_releases` | read | provider, book_id | source, title, author, content_type, languages, expand_search, indexers |
| `shelfmark_source_record` | read | source, record_id | |
| `shelfmark_release_inspect` | read | source, source_id | title, author, content_type |
| `shelfmark_download_release` | write | source, source_id, title, content_type | author, format, priority |
| `shelfmark_cross_format` | read | | |
| `shelfmark_cross_format_tags_preview` | read | | |
| `shelfmark_cross_format_tags_apply` | write, asks first | | |
| `shelfmark_series_gaps` | read | | |
| `shelfmark_batch_requests` | write | provider, content_type, provider_ids, titles, authors | |
| `shelfmark_admin_requests` | write | | limit, offset, status |
| `shelfmark_approve_request` | write | request_id | |
| `shelfmark_reject_request` | write, asks first | request_id | |
| `shelfmark_reopen_request` | write | request_id | |
| `shelfmark_series_gap_requests` | write | series_id, provider_ids, content_type | |

## Every address of Shelfmark

For people who work on the code. Shelfmark 1.9.2 has 78 addresses for its API, and Yarr uses 42 of
them. The table also lists those of its web page.

| File | Method | Address | Action, or why not |
|---|---|---|---|
| [activity_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/activity_routes.py) | GET | `/api/activity/snapshot` | shelfmark_activity |
| [activity_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/activity_routes.py) | POST | `/api/activity/dismiss` | shelfmark_dismiss |
| [activity_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/activity_routes.py) | POST | `/api/activity/dismiss-many` | shelfmark_dismiss_many |
| [activity_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/activity_routes.py) | GET | `/api/activity/history` | shelfmark_history |
| [activity_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/activity_routes.py) | DELETE | `/api/activity/history` | shelfmark_clear_history |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | GET | `/api/admin/users` | No. Shows or changes other people's accounts and settings |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | POST | `/api/admin/users` | No. Shows or changes other people's accounts and settings |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | GET | `/api/admin/users/<int:user_id>` | No. Shows or changes other people's accounts and settings |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | PUT | `/api/admin/users/<int:user_id>` | No. Shows or changes other people's accounts and settings |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | POST | `/api/admin/users/sync-cwa` | No. Shows or changes other people's accounts and settings |
| [admin_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_routes.py) | DELETE | `/api/admin/users/<int:user_id>` | No. Shows or changes other people's accounts and settings |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/download-defaults` | No. Shows or changes other people's accounts and settings |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/booklore-options` | No. Shows or changes other people's accounts and settings |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/users/<int:user_id>/delivery-preferences` | No. Shows or changes other people's accounts and settings |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/users/<int:user_id>/search-preferences` | No. Shows or changes other people's accounts and settings |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/users/<int:user_id>/notification-preferences` | No. Shows or changes other people's accounts and settings |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | POST | `/api/admin/users/<int:user_id>/notification-preferences/test` | No. Shows or changes other people's accounts and settings |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/settings/overrides-summary` | No. Shows or changes other people's accounts and settings |
| [admin_settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/admin_settings_routes.py) | GET | `/api/admin/users/<int:user_id>/effective-settings` | No. Shows or changes other people's accounts and settings |
| [auth_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/auth_routes.py) | POST | `/api/auth/login` | No. Yarr signs in with its key |
| [auth_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/auth_routes.py) | POST | `/api/auth/logout` | No. Yarr signs in with its key |
| [auth_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/auth_routes.py) | GET | `/api/auth/check` | No. Yarr signs in with its key |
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
| [oidc_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/oidc_routes.py) | GET | `/api/auth/oidc/login` | No. Yarr signs in with its key |
| [oidc_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/oidc_routes.py) | GET | `/api/auth/oidc/callback` | No. Yarr signs in with its key |
| [onboarding_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/onboarding_routes.py) | GET | `/api/onboarding` | No. Changes how Shelfmark is set up |
| [onboarding_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/onboarding_routes.py) | POST | `/api/onboarding` | No. Changes how Shelfmark is set up |
| [onboarding_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/onboarding_routes.py) | POST | `/api/onboarding/skip` | No. Changes how Shelfmark is set up |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | GET | `/api/status` | shelfmark_queue |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | GET | `/api/localdownload` | No. Sends the book itself |
| [queue_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/queue_routes.py) | GET | `/api/covers/<cover_id>` | No. Opens any address you give it |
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
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | GET | `/api/admin/requests/rejected-hidden` | No. Only about what an admin sees |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | POST | `/api/admin/requests/<int:request_id>/rejected-hidden` | No. Only about what an admin sees |
| [request_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/request_routes.py) | POST | `/api/admin/requests/<int:request_id>/reopen` | shelfmark_reopen_request |
| [self_user_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/self_user_routes.py) | GET | `/api/users/me/edit-context` | No. Shows keys, changes your account or sends messages |
| [self_user_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/self_user_routes.py) | GET | `/api/users/me/secrets/<key>` | No. Shows keys, changes your account or sends messages |
| [self_user_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/self_user_routes.py) | POST | `/api/users/me/notification-preferences/test` | No. Shows keys, changes your account or sends messages |
| [self_user_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/self_user_routes.py) | PUT | `/api/users/me` | No. Shows keys, changes your account or sends messages |
| [series_gap_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/series_gap_routes.py) | GET | `/api/admin/series-gaps` | shelfmark_series_gaps |
| [series_gap_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/series_gap_routes.py) | POST | `/api/admin/series-gaps/requests` | shelfmark_series_gap_requests |
| [settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/settings_routes.py) | GET | `/api/settings` | No. Could show secrets or run things |
| [settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/settings_routes.py) | GET | `/api/settings/<tab_name>` | No. Could show secrets or run things |
| [settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/settings_routes.py) | PUT | `/api/settings/<tab_name>` | No. Could show secrets or run things |
| [settings_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/settings_routes.py) | POST | `/api/settings/<tab_name>/action/<action_key>` | No. Could show secrets or run things |
| [stats_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/stats_routes.py) | GET | `/api/stats` | shelfmark_stats |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/assets/<path:filename>` | No. Part of the web page |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/` | No. Part of the web page |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/theme-init.js` | No. Part of the web page |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/logo.png` | No. Part of the web page |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/favicon.ico` | No. Part of the web page |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/favico<path:_>` | No. Part of the web page |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/api/config` | shelfmark_config |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/api/health` | shelfmark_health |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/<path:path>` | No. Part of the web page |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/api/debug` | No. Could show secrets |
| [system_routes.py](https://github.com/calibrain/shelfmark/blob/v1.9.2/shelfmark/core/system_routes.py) | GET | `/api/restart` | No. Restarts Shelfmark |
