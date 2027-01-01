//! Audiobookshelf typed commands.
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
pub const AUDIOBOOKSHELF_COMMANDS: &[CommandDescriptor] = &[
    read(
        "abs_libraries",
        "List accessible audiobook and podcast libraries.",
        &["service"],
        &[],
        &[],
        libraries,
    ),
    read(
        "abs_items",
        "List library items (zero-based page, bounded limit).",
        &["service", "library_id"],
        &["limit", "page"],
        &[
            ("library_id", StringParam),
            ("limit", Integer),
            ("page", Integer),
        ],
        items,
    ),
    read(
        "abs_search",
        "Search one library with query and bounded result limit.",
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
        "abs_item",
        "Get expanded item details and current user's progress; optional podcast episode ID.",
        &["service", "id"],
        &["episode_id"],
        &[("id", StringParam), ("episode_id", StringParam)],
        item,
    ),
    read(
        "abs_in_progress",
        "List current user's unfinished items; optional limit.",
        &["service"],
        &["limit"],
        &[("limit", Integer)],
        in_progress,
    ),
    read(
        "abs_progress",
        "Get current user's playback progress by item and optional episode ID.",
        &["service", "id"],
        &["episode_id"],
        &[("id", StringParam), ("episode_id", StringParam)],
        progress,
    ),
    CommandDescriptor {
        name: "abs_set_progress",
        capability: Capability::Audiobookshelf,
        description: "Update authenticated user's playback position/duration in integer seconds. Exact end marks complete. Cannot modify other users.",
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
        capability: Capability::Audiobookshelf,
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
fn libraries<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.abs_libraries(&string_arg(a, "service")?).await })
}
fn items<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.abs_items(
            &string_arg(a, "service")?,
            &string_arg(a, "library_id")?,
            optional_i64(a, "limit")?,
            optional_i64(a, "page")?,
        )
        .await
    })
}
fn search<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.abs_search(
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
        svc.abs_item(
            &string_arg(a, "service")?,
            &string_arg(a, "id")?,
            optional_string(a, "episode_id")?.as_deref(),
        )
        .await
    })
}
fn in_progress<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.abs_in_progress(&string_arg(a, "service")?, optional_i64(a, "limit")?)
            .await
    })
}
fn progress<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.abs_progress(
            &string_arg(a, "service")?,
            &string_arg(a, "id")?,
            optional_string(a, "episode_id")?.as_deref(),
        )
        .await
    })
}
fn set_progress<'a>(svc: &'a YarrService, a: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.abs_set_progress(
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
#[path = "audiobookshelf_tests.rs"]
mod tests;
