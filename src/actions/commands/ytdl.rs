//! Curated, typed Rytdl tool calls. No arbitrary destination or tool passthrough.

use crate::{
    actions::{
        model::{READ_SCOPE, WRITE_SCOPE},
        parse::{bool_arg, optional_i64, optional_string, string_arg},
        registry::{
            CommandDescriptor, CommandFuture, CommandHandler,
            ParamType::{Boolean, Integer, String as StringParam},
        },
    },
    app::YarrService,
    capability::Capability,
};
use serde_json::Value;

pub const YTDL_COMMANDS: &[CommandDescriptor] = &[
    read(
        "ytdl_stats",
        "Read Rytdl download ledger summary; optional recent entry limit (0–100).",
        &["service"],
        &["limit"],
        &[("limit", Integer)],
        handle_stats,
    ),
    read(
        "ytdl_search",
        "Search YouTube using Rytdl without downloading; optional result limit (1–25).",
        &["service", "query"],
        &["limit"],
        &[("query", StringParam), ("limit", Integer)],
        handle_search,
    ),
    read(
        "ytdl_probe",
        "Inspect metadata for one public HTTPS YouTube media URL without downloading.",
        &["service", "url"],
        &[],
        &[("url", StringParam)],
        handle_probe,
    ),
    CommandDescriptor {
        name: "ytdl_download",
        capability: Capability::Ytdl,
        description: "Download media you are authorized to retrieve using Rytdl's administrator-configured destination; never accepts destination or executable overrides. Inspect stats before retrying an uncertain result.",
        required_scope: WRITE_SCOPE,
        required_params: &["service", "url"],
        optional_params: &["mode", "audio_format", "max_height", "use_archive"],
        destructive: false,
        mutates: true,
        typed_params: &[
            ("url", StringParam),
            ("mode", StringParam),
            ("audio_format", StringParam),
            ("max_height", Integer),
            ("use_archive", Boolean),
        ],
        handler: handle_download,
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
        capability: Capability::Ytdl,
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

fn handle_stats<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.ytdl_stats(&string_arg(args, "service")?, optional_i64(args, "limit")?)
            .await
    })
}
fn handle_search<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.ytdl_search(
            &string_arg(args, "service")?,
            &string_arg(args, "query")?,
            optional_i64(args, "limit")?,
        )
        .await
    })
}
fn handle_probe<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.ytdl_probe(&string_arg(args, "service")?, &string_arg(args, "url")?)
            .await
    })
}
fn handle_download<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.ytdl_download(
            &string_arg(args, "service")?,
            &string_arg(args, "url")?,
            optional_string(args, "mode")?.as_deref(),
            optional_string(args, "audio_format")?.as_deref(),
            optional_i64(args, "max_height")?,
            bool_arg(args, "use_archive")?,
        )
        .await
    })
}
