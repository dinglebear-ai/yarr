//! Shelfmark curated commands.

use crate::actions::model::{READ_SCOPE, WRITE_SCOPE};
use crate::actions::parse::{optional_i64, optional_string, string_arg};
use crate::actions::registry::ParamType::{Integer, String as StringParam};
use crate::actions::registry::{CommandDescriptor, CommandFuture, CommandHandler, ParamType};
use crate::app::{YarrService, shelfmark::BookRequest};
use crate::capability::Capability;
use serde_json::Value;

pub const SHELFMARK_COMMANDS: &[CommandDescriptor] = &[
    read(
        "shelfmark_stats",
        "Shelfmark dashboard statistics (supports read-only key).",
        &[],
        &[],
        stats,
    ),
    read(
        "shelfmark_queue",
        "Shelfmark download queue status.",
        &[],
        &[],
        queue,
    ),
    read(
        "shelfmark_active",
        "Shelfmark active queue task IDs.",
        &[],
        &[],
        active,
    ),
    read(
        "shelfmark_providers",
        "Shelfmark configured book metadata providers.",
        &[],
        &[],
        providers,
    ),
    CommandDescriptor {
        name: "shelfmark_search",
        capability: Capability::Shelfmark,
        description: "Search book metadata by query, optionally provider, content_type, limit and page.",
        required_scope: READ_SCOPE,
        required_params: &["service", "query"],
        optional_params: &["provider", "content_type", "limit", "page"],
        typed_params: &[
            ("query", StringParam),
            ("provider", StringParam),
            ("content_type", StringParam),
            ("limit", Integer),
            ("page", Integer),
        ],
        destructive: false,
        mutates: false,
        handler: search,
    },
    read(
        "shelfmark_requests",
        "Shelfmark existing book requests (paged).",
        &["limit", "offset"],
        &[("limit", Integer), ("offset", Integer)],
        requests,
    ),
    CommandDescriptor {
        name: "shelfmark_add_request",
        capability: Capability::Shelfmark,
        description: "Create a metadata-backed book-level request as the configured Shelfmark identity; upstream policy decides whether the request is allowed.",
        required_scope: WRITE_SCOPE,
        required_params: &[
            "service",
            "title",
            "author",
            "provider",
            "provider_id",
            "content_type",
        ],
        optional_params: &["source", "note"],
        typed_params: &[
            ("title", StringParam),
            ("author", StringParam),
            ("provider", StringParam),
            ("provider_id", StringParam),
            ("content_type", StringParam),
            ("source", StringParam),
            ("note", StringParam),
        ],
        destructive: false,
        mutates: true,
        handler: add_request,
    },
    CommandDescriptor {
        name: "shelfmark_cancel",
        capability: Capability::Shelfmark,
        description: "Cancel one Shelfmark download by exact queue task ID (destructive).",
        required_scope: WRITE_SCOPE,
        required_params: &["service", "id"],
        optional_params: &[],
        typed_params: &[("id", StringParam)],
        destructive: true,
        mutates: true,
        handler: cancel,
    },
];
const fn read(
    name: &'static str,
    description: &'static str,
    optional_params: &'static [&'static str],
    typed_params: &'static [(&'static str, ParamType)],
    handler: CommandHandler,
) -> CommandDescriptor {
    CommandDescriptor {
        name,
        capability: Capability::Shelfmark,
        description,
        required_scope: READ_SCOPE,
        required_params: &["service"],
        optional_params,
        typed_params,
        destructive: false,
        mutates: false,
        handler,
    }
}
fn stats<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.shelfmark_stats(&string_arg(args, "service")?).await })
}
fn queue<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.shelfmark_queue(&string_arg(args, "service")?).await })
}
fn active<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.shelfmark_active(&string_arg(args, "service")?).await })
}
fn providers<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.shelfmark_providers(&string_arg(args, "service")?).await })
}
fn search<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.shelfmark_search(
            &string_arg(args, "service")?,
            &string_arg(args, "query")?,
            optional_string(args, "provider")?.as_deref(),
            optional_string(args, "content_type")?.as_deref(),
            optional_i64(args, "limit")?,
            optional_i64(args, "page")?,
        )
        .await
    })
}
fn requests<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.shelfmark_requests(
            &string_arg(args, "service")?,
            optional_i64(args, "limit")?,
            optional_i64(args, "offset")?,
        )
        .await
    })
}
fn cancel<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.shelfmark_cancel(&string_arg(args, "service")?, &string_arg(args, "id")?)
            .await
    })
}

fn add_request<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.shelfmark_add_request(
            &string_arg(args, "service")?,
            BookRequest {
                title: &string_arg(args, "title")?,
                author: &string_arg(args, "author")?,
                provider: &string_arg(args, "provider")?,
                provider_id: &string_arg(args, "provider_id")?,
                content_type: &string_arg(args, "content_type")?,
                source: optional_string(args, "source")?.as_deref(),
                note: optional_string(args, "note")?.as_deref(),
            },
        )
        .await
    })
}
