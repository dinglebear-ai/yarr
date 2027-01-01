//! Endpoint mappings for the curated capabilities that still ship hand-written
//! commands: Stats (tautulli), `DownloadClient` (sabnzbd/qbittorrent), Subtitles
//! (bazarr), Trace (tracearr), Shelfmark, `MeTube`, Audiobookshelf and portable
//! player actions. Generated `OpenAPI` operations are documented separately.

#[derive(Debug, Clone, Copy)]
pub(super) struct EndpointRow {
    pub(super) action: &'static str,
    pub(super) tools: &'static str,
    pub(super) endpoint: &'static str,
    pub(super) notes: &'static str,
}

pub(super) const STATS_ENDPOINTS: &[EndpointRow] = &[
    EndpointRow {
        action: "stats_activity",
        tools: "tautulli",
        endpoint: "`GET /api/v2?cmd=get_activity`",
        notes: "",
    },
    EndpointRow {
        action: "stats_history",
        tools: "tautulli",
        endpoint: "`GET /api/v2?cmd=get_history[&start=&length=&user=]`",
        notes: "",
    },
    EndpointRow {
        action: "stats_users",
        tools: "tautulli",
        endpoint: "`GET /api/v2?cmd=get_users`",
        notes: "Returns ID, username and active/archive flags, not play counts.",
    },
    EndpointRow {
        action: "stats_libraries",
        tools: "tautulli",
        endpoint: "`GET /api/v2?cmd=get_library_names`",
        notes: "Returns section ID, name, type and archive flag, not analytics.",
    },
    EndpointRow {
        action: "stats_refresh_libraries",
        tools: "tautulli",
        endpoint: "`GET /api/v2?cmd=refresh_libraries_list`",
        notes: "Runs immediately (not destructive).",
    },
    EndpointRow {
        action: "stats_refresh_users",
        tools: "tautulli",
        endpoint: "`GET /api/v2?cmd=refresh_users_list`",
        notes: "Runs immediately (not destructive).",
    },
    EndpointRow {
        action: "stats_delete_image_cache",
        tools: "tautulli",
        endpoint: "`GET /api/v2?cmd=delete_image_cache`",
        notes: "Runs immediately; destructive, so MCP elicits the connected client for confirmation before dispatch.",
    },
];

pub(super) const DOWNLOAD_ENDPOINTS: &[EndpointRow] = &[
    EndpointRow {
        action: "download_queue",
        tools: "sabnzbd",
        endpoint: "`GET /api?mode=queue&output=json`",
        notes: "qBittorrent uses `GET /api/v2/torrents/info`. MeTube uses `GET /history` (queue and pending only).",
    },
    EndpointRow {
        action: "download_history",
        tools: "sabnzbd",
        endpoint: "`GET /api?mode=history&output=json`",
        notes: "SABnzbd only. `yarr sabnzbd history --start 0 --limit 50 --failed-only`. Returns slim slots including storage and failure reason; limit 1–500.",
    },
    EndpointRow {
        action: "download_add",
        tools: "sabnzbd",
        endpoint: "`GET /api?mode=addurl&name=<url>&output=json`",
        notes: "qBittorrent uses form `POST /api/v2/torrents/add` with `urls=<url>`. MeTube uses `POST /add` for authorized YouTube URLs. Runs immediately.",
    },
    EndpointRow {
        action: "download_pause",
        tools: "sabnzbd",
        endpoint: "one: `GET /api?mode=queue&name=pause&value=<id>&output=json`; all: `GET /api?mode=pause&output=json`",
        notes: "qBittorrent uses form `POST /api/v2/torrents/stop` with `hashes=<hash-or-all>`. MeTube pause is unsupported. Runs immediately.",
    },
    EndpointRow {
        action: "download_resume",
        tools: "sabnzbd",
        endpoint: "one: `GET /api?mode=queue&name=resume&value=<id>&output=json`; all: `GET /api?mode=resume&output=json`",
        notes: "qBittorrent uses form `POST /api/v2/torrents/start` with `hashes=<hash-or-all>`. MeTube checks `GET /history` and uses `POST /start` for one exact pending item. Runs immediately.",
    },
    EndpointRow {
        action: "download_remove",
        tools: "sabnzbd",
        endpoint: "`GET /api?mode=queue&name=delete&value=<id>[&del_files=1]&output=json`",
        notes: "SABnzbd requires explicit IDs, not `all`. If not all requested IDs are confirmed, inspect the queue before retrying. qBittorrent uses form `POST /api/v2/torrents/delete` with `hashes=<hash>` and `deleteFiles={true\\|false}`. MeTube checks `GET /history` and cancels one queue or pending item via `POST /delete`; completed history and file deletion are not supported by the portable action. Runs immediately; destructive, so MCP elicits the connected client for confirmation before dispatch.",
    },
];

pub(super) const SUBTITLES_ENDPOINTS: &[EndpointRow] = &[
    EndpointRow {
        action: "subtitles_status",
        tools: "bazarr",
        endpoint: "`GET /api/system/status`",
        notes: "",
    },
    EndpointRow {
        action: "subtitles_movies",
        tools: "bazarr",
        endpoint: "`GET /api/movies[?start=&length=]`",
        notes: "",
    },
    EndpointRow {
        action: "subtitles_episodes",
        tools: "bazarr",
        endpoint: "`GET /api/episodes` with repeated `seriesid[]` or `episodeid[]`",
        notes: "Exactly one selector. Positive Sonarr IDs, not pagination. CLI: `yarr bazarr episodes --series-id 42` or repeat `--episode-id`. Code Mode: `bazarr.subtitles_episodes({episode_ids:[3,4]})`.",
    },
    EndpointRow {
        action: "subtitles_wanted_episodes",
        tools: "bazarr",
        endpoint: "`GET /api/episodes/wanted[?start=&length=]`",
        notes: "",
    },
    EndpointRow {
        action: "subtitles_wanted_movies",
        tools: "bazarr",
        endpoint: "`GET /api/movies/wanted[?start=&length=]`",
        notes: "",
    },
    EndpointRow {
        action: "subtitles_providers",
        tools: "bazarr",
        endpoint: "`GET /api/providers`",
        notes: "",
    },
    EndpointRow {
        action: "subtitles_languages",
        tools: "bazarr",
        endpoint: "`GET /api/system/languages`",
        notes: "",
    },
];

pub(super) const TRACE_ENDPOINTS: &[EndpointRow] = &[
    EndpointRow {
        action: "trace_v2_servers",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/servers`",
        notes: "List monitored servers.",
    },
    EndpointRow {
        action: "trace_v2_libraries",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/libraries`",
        notes: "List indexed libraries.",
    },
    EndpointRow {
        action: "trace_v2_streams",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/streams`",
        notes: "Active streams, optionally summary only.",
    },
    EndpointRow {
        action: "trace_v2_violations",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/violations`",
        notes: "Violations by server, user, rule, severity or time.",
    },
    EndpointRow {
        action: "trace_v2_violation",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/violations/{id}`",
        notes: "Violation details by UUID.",
    },
    EndpointRow {
        action: "trace_v2_history",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/history`",
        notes: "Session history by user, server, media or time.",
    },
    EndpointRow {
        action: "trace_v2_users",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/users`",
        notes: "List identities, optionally including removed accounts.",
    },
    EndpointRow {
        action: "trace_v2_user",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/users/{id}`",
        notes: "User details by identity UUID.",
    },
    EndpointRow {
        action: "trace_v2_user_stats",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/users/{id}/stats`",
        notes: "Playback stats by identity UUID.",
    },
    EndpointRow {
        action: "trace_v2_user_history",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/users/{id}/history`",
        notes: "Playback history by identity UUID.",
    },
    EndpointRow {
        action: "trace_v2_media",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/media/{ref}`",
        notes: "Media details by UUID or provider ref (movie:tmdb:584).",
    },
    EndpointRow {
        action: "trace_v2_media_children",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/media/{ref}/children`",
        notes: "Children by media UUID or provider ref.",
    },
    EndpointRow {
        action: "trace_v2_media_stats",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/media/{ref}/stats`",
        notes: "Playback totals by media UUID or provider ref.",
    },
    EndpointRow {
        action: "trace_v2_media_history",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/media/{ref}/history`",
        notes: "Playback history by media UUID or provider ref.",
    },
    EndpointRow {
        action: "trace_v2_media_watchers",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/media/{ref}/watchers`",
        notes: "Watchers by media ref; window all_time, last_7 or last_30.",
    },
    EndpointRow {
        action: "trace_v2_recently_added",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/recently-added`",
        notes: "Recent additions, optionally including removed records.",
    },
    EndpointRow {
        action: "trace_v2_watched_media",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/watched-media`",
        notes: "Watched movie, show or episode rollups; min_state watched or partial.",
    },
    EndpointRow {
        action: "trace_v2_top_media",
        tools: "tracearr",
        endpoint: "`GET /api/v2/public/top-media`",
        notes: "Top movie or show rankings by plays, watch_time or viewers (1–365 days).",
    },
    EndpointRow {
        action: "trace_health",
        tools: "tracearr",
        endpoint: "`GET /api/v1/public/health`",
        notes: "",
    },
    EndpointRow {
        action: "trace_stats",
        tools: "tracearr",
        endpoint: "`GET /api/v1/public/stats`",
        notes: "",
    },
    EndpointRow {
        action: "trace_today",
        tools: "tracearr",
        endpoint: "`GET /api/v1/public/stats/today[?timezone=]`",
        notes: "",
    },
    EndpointRow {
        action: "trace_activity",
        tools: "tracearr",
        endpoint: "`GET /api/v1/public/activity[?period=]`",
        notes: "",
    },
    EndpointRow {
        action: "trace_streams",
        tools: "tracearr",
        endpoint: "`GET /api/v1/public/streams[?summary=true]`",
        notes: "",
    },
    EndpointRow {
        action: "trace_users",
        tools: "tracearr",
        endpoint: "`GET /api/v1/public/users[?page=&pageSize=]`",
        notes: "",
    },
    EndpointRow {
        action: "trace_violations",
        tools: "tracearr",
        endpoint: "`GET /api/v1/public/violations[?page=&pageSize=]`",
        notes: "",
    },
    EndpointRow {
        action: "trace_history",
        tools: "tracearr",
        endpoint: "`GET /api/v1/public/history[?page=&pageSize=]`",
        notes: "",
    },
    EndpointRow {
        action: "trace_terminate_stream",
        tools: "tracearr",
        endpoint: "`POST /api/v1/public/streams/{id}/terminate`",
        notes: "Optional JSON `reason`; destructive, so MCP elicits the connected client for confirmation before dispatch.",
    },
];
