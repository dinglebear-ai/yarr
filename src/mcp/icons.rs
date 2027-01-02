//! The pictures apps show for this server and its tools.
//!
//! They are links to the files in `assets/`, so a long tool list stays small.

use rmcp::model::Icon;

const ASSETS: &str = "https://raw.githubusercontent.com/dinglebear-ai/yarr/main/assets";

/// A word in a tool's name, and the picture for it. The first match wins.
const TOOL_ICONS: &[(&str, &str)] = &[
    ("sonarr", "tv"),
    ("radarr", "clapperboard"),
    ("prowlarr", "search"),
    ("seerr", "list-plus"),
    ("tautulli", "chart-column"),
    ("tracearr", "footprints"),
    ("plex", "play"),
    ("jellyfin", "popcorn"),
    ("silo", "library-big"),
    ("sabnzbd", "download"),
    ("qbittorrent", "magnet"),
    ("bazarr", "captions"),
    ("shelfmark", "book-open"),
    ("metube", "square-play"),
    ("audiobookshelf", "headphones"),
];

/// The server's logo. PNG comes first, because every app has to support it.
pub(super) fn server_icons() -> Vec<Icon> {
    vec![
        Icon::new(format!("{ASSETS}/brand/icon-512.png"))
            .with_mime_type("image/png")
            .with_sizes(vec!["512x512".to_owned()]),
        Icon::new(format!("{ASSETS}/brand/icon.svg"))
            .with_mime_type("image/svg+xml")
            .with_sizes(vec!["any".to_owned()]),
    ]
}

/// The picture of one tool, or the server's logo when no word matches.
pub(super) fn tool_icons(name: &str) -> Vec<Icon> {
    let file = TOOL_ICONS
        .iter()
        .find(|(word, _)| name.contains(word))
        .map_or_else(
            || "brand/icon-64.png".to_owned(),
            |(_, icon)| format!("icons/{icon}.png"),
        );
    vec![
        Icon::new(format!("{ASSETS}/{file}"))
            .with_mime_type("image/png")
            .with_sizes(vec!["64x64".to_owned()]),
    ]
}

#[cfg(test)]
#[path = "icons_tests.rs"]
mod tests;
