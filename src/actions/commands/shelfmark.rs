//! Shelfmark curated commands.

use crate::actions::model::{READ_SCOPE, WRITE_SCOPE};
use crate::actions::parse::{optional_i64, optional_string, string_arg};
use crate::actions::registry::ParamType::{
    Boolean, Integer, IntegerArray, String as StringParam, StringArray,
};
use crate::actions::registry::{CommandDescriptor, CommandFuture, CommandHandler, ParamType};
use crate::app::{
    YarrService,
    shelfmark::{BookRequest, ShelfmarkOperation},
};
use crate::capability::Capability;
use serde_json::Value;

// Declare a fixed operation's registry metadata and its shared typed handler in
// one place. The closure is a plain function pointer (no captured data).
macro_rules! operation {
    ($name:literal, $op:ident, $scope:ident, $destructive:literal, $mutates:literal, $description:literal, $required:expr, $optional:expr, $types:expr) => {
        CommandDescriptor {
            name: $name,
            capability: Capability::Shelfmark,
            description: $description,
            required_scope: $scope,
            required_params: $required,
            optional_params: $optional,
            typed_params: $types,
            destructive: $destructive,
            mutates: $mutates,
            handler: |svc, args| {
                Box::pin(async move {
                    svc.shelfmark_operation(
                        &string_arg(args, "service")?,
                        ShelfmarkOperation::$op,
                        args,
                    )
                    .await
                })
            },
        }
    };
}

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
        &["limit", "offset", "status"],
        &[
            ("limit", Integer),
            ("offset", Integer),
            ("status", StringParam),
        ],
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
    operation!(
        "shelfmark_health",
        Health,
        READ_SCOPE,
        false,
        false,
        "Shelfmark public health.",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_config",
        Config,
        READ_SCOPE,
        false,
        false,
        "Frontend configuration (non-secret projection).",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_metadata_config",
        MetadataConfig,
        READ_SCOPE,
        false,
        false,
        "Metadata provider search configuration.",
        &["service"],
        &["provider", "content_type"],
        &[("provider", StringParam), ("content_type", StringParam)]
    ),
    operation!(
        "shelfmark_field_options",
        FieldOptions,
        READ_SCOPE,
        false,
        false,
        "Metadata provider search-field options.",
        &["service", "field"],
        &["provider", "content_type", "query"],
        &[
            ("field", StringParam),
            ("provider", StringParam),
            ("content_type", StringParam),
            ("query", StringParam)
        ]
    ),
    operation!(
        "shelfmark_book",
        Book,
        READ_SCOPE,
        false,
        false,
        "Book metadata and library ownership by provider and book ID.",
        &["service", "provider", "book_id"],
        &[],
        &[("provider", StringParam), ("book_id", StringParam)]
    ),
    operation!(
        "shelfmark_book_targets",
        BookTargets,
        READ_SCOPE,
        false,
        false,
        "Provider-managed lists and shelves for a book.",
        &["service", "provider", "book_id"],
        &[],
        &[("provider", StringParam), ("book_id", StringParam)]
    ),
    operation!(
        "shelfmark_book_targets_batch",
        BookTargetsBatch,
        READ_SCOPE,
        false,
        false,
        "Read provider-managed targets for up to 50 book IDs.",
        &["service", "provider", "book_ids"],
        &[],
        &[("provider", StringParam), ("book_ids", StringArray)]
    ),
    operation!(
        "shelfmark_book_target_set",
        BookTargetSet,
        WRITE_SCOPE,
        false,
        true,
        "Update membership of one provider-managed list or shelf.",
        &["service", "provider", "book_id", "target", "selected"],
        &[],
        &[
            ("provider", StringParam),
            ("book_id", StringParam),
            ("target", StringParam),
            ("selected", Boolean)
        ]
    ),
    operation!(
        "shelfmark_queue_order",
        QueueOrder,
        READ_SCOPE,
        false,
        false,
        "Current queue order and priority.",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_retry",
        Retry,
        WRITE_SCOPE,
        false,
        true,
        "Retry one failed download by task ID.",
        &["service", "id"],
        &[],
        &[("id", StringParam)]
    ),
    operation!(
        "shelfmark_priority",
        Priority,
        WRITE_SCOPE,
        false,
        true,
        "Set priority for one queued download (lower = higher).",
        &["service", "id", "priority"],
        &[],
        &[("id", StringParam), ("priority", Integer)]
    ),
    operation!(
        "shelfmark_reorder",
        Reorder,
        WRITE_SCOPE,
        false,
        true,
        "Set priorities for up to 50 exact queue IDs.",
        &["service", "task_ids", "priorities"],
        &[],
        &[("task_ids", StringArray), ("priorities", IntegerArray)]
    ),
    operation!(
        "shelfmark_activity",
        Activity,
        READ_SCOPE,
        false,
        false,
        "Current activity snapshot for configured upstream identity.",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_history",
        History,
        READ_SCOPE,
        false,
        false,
        "Activity history for configured upstream identity (paged).",
        &["service"],
        &["limit", "offset"],
        &[("limit", Integer), ("offset", Integer)]
    ),
    operation!(
        "shelfmark_dismiss",
        Dismiss,
        WRITE_SCOPE,
        false,
        true,
        "Dismiss one download or request from activity view.",
        &["service", "item_key"],
        &[],
        &[("item_key", StringParam)]
    ),
    operation!(
        "shelfmark_dismiss_many",
        DismissMany,
        WRITE_SCOPE,
        false,
        true,
        "Dismiss up to 50 exact prefixed activity keys.",
        &["service", "item_keys"],
        &[],
        &[("item_keys", StringArray)]
    ),
    operation!(
        "shelfmark_clear_history",
        ClearHistory,
        WRITE_SCOPE,
        true,
        true,
        "Clear the configured identity's saved activity history.",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_request_policy",
        RequestPolicy,
        READ_SCOPE,
        false,
        false,
        "Effective request policy for configured upstream identity.",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_cancel_request",
        CancelRequest,
        WRITE_SCOPE,
        true,
        true,
        "Cancel one own pending book request by exact positive ID.",
        &["service", "request_id"],
        &[],
        &[("request_id", Integer)]
    ),
    operation!(
        "shelfmark_request_counts",
        RequestCounts,
        READ_SCOPE,
        false,
        false,
        "Aggregate request counts; upstream admin permission required.",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_release_sources",
        ReleaseSources,
        READ_SCOPE,
        false,
        false,
        "List configured release source capabilities.",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_releases",
        Releases,
        READ_SCOPE,
        false,
        false,
        "Search enabled release sources for a metadata book.",
        &["service", "provider", "book_id"],
        &[
            "source",
            "title",
            "author",
            "content_type",
            "languages",
            "expand_search",
            "indexers"
        ],
        &[
            ("provider", StringParam),
            ("book_id", StringParam),
            ("source", StringParam),
            ("title", StringParam),
            ("author", StringParam),
            ("content_type", StringParam),
            ("languages", StringParam),
            ("expand_search", Boolean),
            ("indexers", StringParam)
        ]
    ),
    operation!(
        "shelfmark_source_record",
        SourceRecord,
        READ_SCOPE,
        false,
        false,
        "Resolve one exact source-native browse record.",
        &["service", "source", "record_id"],
        &[],
        &[("source", StringParam), ("record_id", StringParam)]
    ),
    operation!(
        "shelfmark_release_inspect",
        ReleaseInspect,
        READ_SCOPE,
        false,
        false,
        "Inspect one provider release for pack/file review; no arbitrary URL or overrides.",
        &["service", "source", "source_id"],
        &["title", "author", "content_type"],
        &[
            ("source", StringParam),
            ("source_id", StringParam),
            ("title", StringParam),
            ("author", StringParam),
            ("content_type", StringParam)
        ]
    ),
    operation!(
        "shelfmark_download_release",
        DownloadRelease,
        WRITE_SCOPE,
        false,
        true,
        "Queue an authorized release by exact source and opaque release ID; no URL, identity or destination overrides.",
        &["service", "source", "source_id", "title", "content_type"],
        &["author", "format", "priority"],
        &[
            ("source", StringParam),
            ("source_id", StringParam),
            ("title", StringParam),
            ("content_type", StringParam),
            ("author", StringParam),
            ("format", StringParam),
            ("priority", Integer)
        ]
    ),
    operation!(
        "shelfmark_cross_format",
        CrossFormat,
        READ_SCOPE,
        false,
        false,
        "Report works present in both configured libraries; upstream admin required.",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_cross_format_tags_preview",
        CrossFormatTagsPreview,
        READ_SCOPE,
        false,
        false,
        "Preview cross-format tags without writing (upstream dry_run=true).",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_cross_format_tags_apply",
        CrossFormatTagsApply,
        WRITE_SCOPE,
        true,
        true,
        "Apply the configured cross-format tag synchronization (may remove stale tags); upstream admin required.",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_series_gaps",
        SeriesGaps,
        READ_SCOPE,
        false,
        false,
        "Read cached series gaps; does not trigger refresh.",
        &["service"],
        &[],
        &[]
    ),
    operation!(
        "shelfmark_batch_requests",
        BatchRequests,
        WRITE_SCOPE,
        false,
        true,
        "Submit metadata-only batch book requests for the current principal.",
        &[
            "service",
            "provider",
            "content_type",
            "provider_ids",
            "titles",
            "authors"
        ],
        &[],
        &[
            ("provider", StringParam),
            ("content_type", StringParam),
            ("provider_ids", StringArray),
            ("titles", StringArray),
            ("authors", StringArray)
        ]
    ),
    operation!(
        "shelfmark_admin_requests",
        AdminRequests,
        WRITE_SCOPE,
        false,
        false,
        "List bounded administrative request metadata without identity or reviewer data.",
        &["service"],
        &["limit", "offset", "status"],
        &[
            ("limit", Integer),
            ("offset", Integer),
            ("status", StringParam)
        ]
    ),
    operation!(
        "shelfmark_approve_request",
        ApproveRequest,
        WRITE_SCOPE,
        false,
        true,
        "Manually approve an existing request; no release override.",
        &["service", "request_id"],
        &[],
        &[("request_id", Integer)]
    ),
    operation!(
        "shelfmark_reject_request",
        RejectRequest,
        WRITE_SCOPE,
        true,
        true,
        "Reject an existing request; upstream admin required.",
        &["service", "request_id"],
        &[],
        &[("request_id", Integer)]
    ),
    operation!(
        "shelfmark_reopen_request",
        ReopenRequest,
        WRITE_SCOPE,
        false,
        true,
        "Reopen an existing rejected request; upstream admin required.",
        &["service", "request_id"],
        &[],
        &[("request_id", Integer)]
    ),
    operation!(
        "shelfmark_series_gap_requests",
        SeriesGapRequests,
        WRITE_SCOPE,
        false,
        true,
        "Request selected volumes in one known series; upstream admin required.",
        &["service", "series_id", "provider_ids", "content_type"],
        &[],
        &[
            ("series_id", Integer),
            ("provider_ids", StringArray),
            ("content_type", StringParam)
        ]
    ),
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
            optional_string(args, "status")?.as_deref(),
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

#[cfg(test)]
#[path = "shelfmark_tests.rs"]
mod tests;
