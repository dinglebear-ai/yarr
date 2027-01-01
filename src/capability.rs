//! Capability model: the single source of truth for what each `ServiceKind`
//! can do and how it is addressed.
//!
//! Three previously-independent `ServiceKind` match sites (auth, query-injection,
//! path validation) re-expressed the same capability topology three different
//! ways. This module collapses that into one [`KindDescriptor`] table so adding a
//! kind is a single-line change rather than shotgun surgery.
//!
//! The inherent `impl ServiceKind` lives here (not in `config.rs`) to keep the
//! config module focused on config and this module the SSOT for capabilities.

use serde::Serialize;

use crate::config::ServiceKind;

/// Broad behavioural class a service belongs to. Curated commands target a
/// `Capability`, not a specific kind, so e.g. an `ArrManager` command works for
/// both Sonarr and Radarr without per-kind lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    /// Sonarr / Radarr — `/api/v3` resource managers.
    ArrManager,
    /// Prowlarr — indexer manager.
    Indexer,
    /// Shared downloader actions (SABnzbd / qBittorrent / MeTube).
    DownloadClient,
    /// Plex / Jellyfin — media servers.
    MediaServer,
    /// Overseerr and Seerr — request manager.
    Requests,
    /// Tautulli — stats/analytics.
    Stats,
    /// Bazarr — subtitle automation.
    Subtitles,
    /// Tracearr — public stream/activity analytics.
    Trace,
    /// Shelfmark — book metadata and download queue.
    Shelfmark,
    /// MeTube download manager.
    Metube,
    /// Audiobookshelf library and playback progress.
    Audiobookshelf,
    /// Kinds with no curated command surface yet — generic passthrough only.
    GenericOnly,
}

/// Explicit adapter topology for shared downloader actions. A service's
/// authentication mechanism never determines its business protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadAdapter {
    Sabnzbd,
    Qbittorrent,
    Metube,
}

/// How a service authenticates an HTTP request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthStyle {
    /// `X-Api-Key` header (the *arr family, Overseerr, Bazarr, …).
    ApiKeyHeader,
    /// API key appended to the query string (SABnzbd, Tautulli).
    QueryApiKey,
    /// Username/password cookie session (qBittorrent).
    CookieSession,
    /// `X-Plex-Token` query parameter (Plex).
    PlexToken,
    /// `X-Emby-Token` header (Jellyfin).
    JellyfinToken,
    /// `Authorization: Bearer ...` header.
    BearerToken,
}

/// Static, per-kind description of api versioning, auth, and resource shape.
/// Looked up once via [`ServiceKind::descriptor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KindDescriptor {
    pub capability: Capability,
    /// Canonical API prefix, e.g. `/api/v3`. Empty for kinds with no fixed prefix.
    pub api_prefix: &'static str,
    pub auth_style: AuthStyle,
    /// Primary resource noun for *arr managers (`series`, `movie`, `artist`, …).
    pub resource_noun: Option<&'static str>,
    /// Path prefixes the generic passthrough is allowed to reach for this kind.
    ///
    /// Drives [`crate::yarr::helpers::validate_service_path`]. This keeps the
    /// allowlist next to the rest of the kind's topology (LD3) while preserving
    /// the strict v1/v3 separation that `api_prefix` alone cannot express for
    /// media servers (Plex/Jellyfin use resource-noun roots, not `/api/vN`).
    pub path_allowlist: &'static [&'static str],
    /// True when an ArrManager kind exposes a separate metadata-profile axis.
    /// The currently supported ArrManager services do not, but keeping the
    /// field preserves the typed extension seam without admitting unsupported
    /// service kinds.
    pub has_metadata_profiles: bool,
}

impl KindDescriptor {
    /// True when the API key/token travels in the query string rather than a
    /// header — i.e. the `QueryApiKey` (SABnzbd, Tautulli) and `PlexToken` (Plex)
    /// auth styles. Derived from `auth_style` so it can never drift out of sync
    /// with the auth topology (previously a hand-maintained `query_api` field).
    pub fn query_api(self) -> bool {
        matches!(
            self.auth_style,
            AuthStyle::QueryApiKey | AuthStyle::PlexToken
        )
    }
}

impl ServiceKind {
    /// Broad capability class for this kind.
    pub fn capability(self) -> Capability {
        self.descriptor().capability
    }

    /// The downloader protocol implemented by a configured service kind.
    pub fn download_adapter(self) -> Option<DownloadAdapter> {
        match self {
            Self::Sabnzbd => Some(DownloadAdapter::Sabnzbd),
            Self::Qbittorrent => Some(DownloadAdapter::Qbittorrent),
            Self::Metube => Some(DownloadAdapter::Metube),
            _ => None,
        }
    }

    /// A kind retains its native capability and may implement shared actions.
    pub fn supports_capability(self, capability: Capability) -> bool {
        self.capability() == capability
            || (capability == Capability::DownloadClient && self.download_adapter().is_some())
    }

    /// Full static descriptor for this kind. Single lookup site for auth style,
    /// api prefix, resource noun, and query-api topology.
    pub fn descriptor(self) -> KindDescriptor {
        match self {
            Self::Sonarr => KindDescriptor {
                capability: Capability::ArrManager,
                api_prefix: "/api/v3",
                auth_style: AuthStyle::ApiKeyHeader,
                resource_noun: Some("series"),
                path_allowlist: &["/api/v3"],
                has_metadata_profiles: false,
            },
            Self::Radarr => KindDescriptor {
                capability: Capability::ArrManager,
                api_prefix: "/api/v3",
                auth_style: AuthStyle::ApiKeyHeader,
                resource_noun: Some("movie"),
                path_allowlist: &["/api/v3"],
                has_metadata_profiles: false,
            },
            Self::Prowlarr => KindDescriptor {
                capability: Capability::Indexer,
                api_prefix: "/api/v1",
                auth_style: AuthStyle::ApiKeyHeader,
                resource_noun: Some("indexer"),
                path_allowlist: &["/api/v1"],
                has_metadata_profiles: false,
            },
            Self::Overseerr | Self::Seerr => KindDescriptor {
                capability: Capability::Requests,
                api_prefix: "/api/v1",
                auth_style: AuthStyle::ApiKeyHeader,
                resource_noun: Some("request"),
                path_allowlist: &["/api/v1"],
                has_metadata_profiles: false,
            },
            Self::Tautulli => KindDescriptor {
                capability: Capability::Stats,
                api_prefix: "/api/v2",
                auth_style: AuthStyle::QueryApiKey,
                resource_noun: None,
                path_allowlist: &["/api", "/api/v2"],
                has_metadata_profiles: false,
            },
            Self::Sabnzbd => KindDescriptor {
                capability: Capability::DownloadClient,
                api_prefix: "/api",
                auth_style: AuthStyle::QueryApiKey,
                resource_noun: None,
                path_allowlist: &["/api", "/api/v2"],
                has_metadata_profiles: false,
            },
            Self::Qbittorrent => KindDescriptor {
                capability: Capability::DownloadClient,
                api_prefix: "/api/v2",
                auth_style: AuthStyle::CookieSession,
                resource_noun: None,
                path_allowlist: &["/api/v2"],
                has_metadata_profiles: false,
            },
            Self::Plex => KindDescriptor {
                capability: Capability::MediaServer,
                api_prefix: "",
                auth_style: AuthStyle::PlexToken,
                resource_noun: None,
                path_allowlist: &["/identity", "/library", "/status", "/servers"],
                has_metadata_profiles: false,
            },
            Self::Jellyfin => KindDescriptor {
                capability: Capability::MediaServer,
                api_prefix: "",
                auth_style: AuthStyle::JellyfinToken,
                resource_noun: None,
                path_allowlist: &["/System", "/Items", "/Users", "/Library", "/Sessions"],
                has_metadata_profiles: false,
            },
            Self::Silo => KindDescriptor {
                capability: Capability::MediaServer,
                api_prefix: "",
                auth_style: AuthStyle::JellyfinToken,
                resource_noun: None,
                path_allowlist: &[
                    "/System/Info/Public",
                    "/Items",
                    "/UserViews",
                    "/Search/Hints",
                    "/UserItems/Resume",
                    "/Shows",
                    "/Sessions",
                ],
                has_metadata_profiles: false,
            },
            Self::Tracearr => KindDescriptor {
                capability: Capability::Trace,
                api_prefix: "/api/v1",
                auth_style: AuthStyle::BearerToken,
                resource_noun: None,
                path_allowlist: &["/health", "/api/v1", "/api/v2/public"],
                has_metadata_profiles: false,
            },
            Self::Metube => KindDescriptor {
                capability: Capability::Metube,
                api_prefix: "",
                auth_style: AuthStyle::BearerToken,
                resource_noun: None,
                path_allowlist: &["/version"],
                has_metadata_profiles: false,
            },
            Self::Audiobookshelf => KindDescriptor {
                capability: Capability::Audiobookshelf,
                api_prefix: "/api",
                auth_style: AuthStyle::BearerToken,
                resource_noun: None,
                path_allowlist: &["/status"],
                has_metadata_profiles: false,
            },
            Self::Shelfmark => KindDescriptor {
                capability: Capability::Shelfmark,
                api_prefix: "/api",
                auth_style: AuthStyle::ApiKeyHeader,
                resource_noun: None,
                // No broad /api passthrough: upstream GET /api/restart mutates.
                path_allowlist: &["/api/health", "/api/stats"],
                has_metadata_profiles: false,
            },
            Self::Bazarr => KindDescriptor {
                capability: Capability::Subtitles,
                api_prefix: "/api",
                auth_style: AuthStyle::ApiKeyHeader,
                resource_noun: None,
                path_allowlist: &["/api", "/api/v2"],
                has_metadata_profiles: false,
            },
        }
    }
}

#[cfg(test)]
#[path = "capability_tests.rs"]
mod tests;
