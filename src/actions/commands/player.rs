//! Portable player commands available to the explicit provider matrix.
use crate::{
    actions::{
        model::{READ_SCOPE, WRITE_SCOPE},
        parse::{optional_i64, optional_string, string_arg},
        registry::{
            CommandDescriptor, CommandFuture, CommandHandler,
            ParamType::{Integer, String as StringParam},
        },
    },
    app::YarrService,
    capability::Capability,
};
use serde_json::Value;
pub const PLAYER_COMMANDS: &[CommandDescriptor] = &[
    read(
        "player_capabilities",
        "Discover supported portable player operations and progress units (capability, not a live auth probe).",
        &["service"],
        &[],
        &[],
        capabilities,
    ),
    read(
        "player_libraries",
        "List accessible libraries in the common player format.",
        &["service"],
        &[],
        &[],
        libraries,
    ),
    read(
        "player_search",
        "Search one library; normalize hits and bound the result count.",
        &["service", "library_id", "query"],
        &["limit"],
        &[
            ("library_id", StringParam),
            ("query", StringParam),
            ("limit", Integer),
        ],
        search,
    ),
    read(
        "player_item",
        "Get normalized parent item details by provider's item ID. Use native Audiobookshelf tools for episode metadata.",
        &["service", "id"],
        &[],
        &[("id", StringParam)],
        item,
    ),
    read(
        "player_progress",
        "Read known stored progress, in seconds; unknown fields remain null. Not active playback control.",
        &["service", "id"],
        &["episode_id"],
        &[("id", StringParam), ("episode_id", StringParam)],
        progress,
    ),
    CommandDescriptor {
        name: "player_set_progress",
        capability: Capability::MediaServer,
        description: "Set account-scoped progress (integer seconds) for Jellyfin or Audiobookshelf; not Plex or Silo. No caller-supplied user identity.",
        required_scope: WRITE_SCOPE,
        required_params: &["service", "id", "position_seconds", "duration_seconds"],
        optional_params: &["episode_id"],
        destructive: false,
        mutates: true,
        typed_params: &[
            ("id", StringParam),
            ("episode_id", StringParam),
            ("position_seconds", Integer),
            ("duration_seconds", Integer),
        ],
        handler: set_progress,
    },
];
const fn read(
    name: &'static str,
    description: &'static str,
    required: &'static [&'static str],
    optional: &'static [&'static str],
    typed: &'static [(&'static str, crate::actions::registry::ParamType)],
    handler: CommandHandler,
) -> CommandDescriptor {
    CommandDescriptor {
        name,
        capability: Capability::MediaServer,
        description,
        required_scope: READ_SCOPE,
        required_params: required,
        optional_params: optional,
        destructive: false,
        mutates: false,
        typed_params: typed,
        handler,
    }
}
fn capabilities<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.player_capabilities(&string_arg(a, "service")?).await })
}
fn libraries<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.player_libraries(&string_arg(a, "service")?).await })
}
fn search<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.player_search(
            &string_arg(a, "service")?,
            &string_arg(a, "library_id")?,
            &string_arg(a, "query")?,
            optional_i64(a, "limit")?,
        )
        .await
    })
}
fn item<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.player_item(
            &string_arg(a, "service")?,
            &string_arg(a, "id")?,
            optional_string(a, "episode_id")?.as_deref(),
        )
        .await
    })
}
fn progress<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.player_progress(
            &string_arg(a, "service")?,
            &string_arg(a, "id")?,
            optional_string(a, "episode_id")?.as_deref(),
        )
        .await
    })
}
fn set_progress<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.player_set_progress(
            &string_arg(a, "service")?,
            &string_arg(a, "id")?,
            optional_string(a, "episode_id")?.as_deref(),
            required_integer(a, "position_seconds")?,
            required_integer(a, "duration_seconds")?,
        )
        .await
    })
}
fn required_integer(args: &Value, key: &str) -> anyhow::Result<i64> {
    optional_i64(args, key)?.ok_or_else(|| anyhow::anyhow!("{key} is required"))
}

#[cfg(test)]
#[path = "player_tests.rs"]
mod tests;
