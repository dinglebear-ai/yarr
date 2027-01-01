//! MeTube curated command descriptors.
use crate::{
    actions::{
        model::{READ_SCOPE, WRITE_SCOPE},
        parse::{bool_arg, optional_string, string_arg},
        registry::{
            CommandDescriptor, CommandFuture, CommandHandler,
            ParamType::{Boolean, String as StringParam},
        },
    },
    app::YarrService,
    capability::Capability,
};
use serde_json::Value;
pub const METUBE_COMMANDS: &[CommandDescriptor] = &[
    read(
        "metube_history",
        "List MeTube queued, pending and completed downloads.",
        history,
    ),
    read(
        "metube_formats",
        "Read upstream format and quality catalog.",
        formats,
    ),
    read(
        "metube_presets",
        "Read configured preset names (no preset override).",
        presets,
    ),
    read(
        "metube_subscriptions",
        "List configured MeTube subscriptions.",
        subscriptions,
    ),
    CommandDescriptor {
        name: "metube_add",
        capability: Capability::Metube,
        description: "Queue one authorized YouTube media item to the configured MeTube destination. Optional `pending` queues without starting. No output path or arbitrary yt-dlp options.",
        required_scope: WRITE_SCOPE,
        required_params: &["service", "url"],
        optional_params: &["download_type", "format", "quality", "pending"],
        destructive: false,
        mutates: true,
        typed_params: &[
            ("url", StringParam),
            ("download_type", StringParam),
            ("format", StringParam),
            ("quality", StringParam),
            ("pending", Boolean),
        ],
        handler: add,
    },
    write(
        "metube_start",
        "Start one pending MeTube item by id.",
        false,
        start,
    ),
    write(
        "metube_cancel",
        "Cancel one queued MeTube download by id (destructive confirmation).",
        true,
        cancel,
    ),
    write(
        "metube_clear",
        "Remove one completed history entry by id (destructive confirmation). MeTube may also delete downloaded files when its server-side DELETE_FILE_ON_TRASHCAN=true; only use this native action if intended.",
        true,
        clear,
    ),
];
const fn read(
    name: &'static str,
    description: &'static str,
    handler: CommandHandler,
) -> CommandDescriptor {
    CommandDescriptor {
        name,
        capability: Capability::Metube,
        description,
        required_scope: READ_SCOPE,
        required_params: &["service"],
        optional_params: &[],
        destructive: false,
        mutates: false,
        typed_params: &[],
        handler,
    }
}
const fn write(
    name: &'static str,
    description: &'static str,
    destructive: bool,
    handler: CommandHandler,
) -> CommandDescriptor {
    CommandDescriptor {
        name,
        capability: Capability::Metube,
        description,
        required_scope: WRITE_SCOPE,
        required_params: &["service", "id"],
        optional_params: &[],
        destructive,
        mutates: true,
        typed_params: &[("id", StringParam)],
        handler,
    }
}
fn history<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.metube_history(&string_arg(args, "service")?).await })
}
fn formats<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.metube_formats(&string_arg(args, "service")?).await })
}
fn presets<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.metube_presets(&string_arg(args, "service")?).await })
}
fn subscriptions<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.metube_subscriptions(&string_arg(args, "service")?)
            .await
    })
}
fn add<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.metube_add(
            &string_arg(args, "service")?,
            &string_arg(args, "url")?,
            optional_string(args, "download_type")?.as_deref(),
            optional_string(args, "format")?.as_deref(),
            optional_string(args, "quality")?.as_deref(),
            bool_arg(args, "pending")?,
        )
        .await
    })
}
fn start<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.metube_start(&string_arg(args, "service")?, &string_arg(args, "id")?)
            .await
    })
}
fn cancel<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.metube_cancel(&string_arg(args, "service")?, &string_arg(args, "id")?)
            .await
    })
}
fn clear<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.metube_clear(&string_arg(args, "service")?, &string_arg(args, "id")?)
            .await
    })
}

#[cfg(test)]
#[path = "metube_tests.rs"]
mod tests;
