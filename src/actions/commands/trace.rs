//! Tracearr curated command descriptors.

use serde_json::Value;

use crate::actions::model::{READ_SCOPE, WRITE_SCOPE};
use crate::actions::parse::{bool_arg, optional_i64, optional_string, string_arg};
use crate::actions::registry::{
    CommandDescriptor, CommandFuture,
    ParamType::{Boolean, Integer, String as StringParam},
};
use crate::app::YarrService;
use crate::capability::Capability;

// Derive discovery, authorization and query validation from the same field list.
macro_rules! v2 {
    ($name:literal, $path:literal, $desc:literal, [$($required:literal => $rt:ident),*], [$($optional:literal => $ot:ident),*]) => {
        CommandDescriptor {
            name: concat!("trace_v2_", $name),
            capability: Capability::Trace,
            description: concat!("Tracearr v2: ", $desc),
            required_scope: READ_SCOPE,
            required_params: &["service", $($required),*],
            optional_params: &[$($optional),*],
            destructive: false,
            mutates: false,
            typed_params: &[$(($required, $rt),)* $(($optional, $ot)),*],
            handler: |svc, args| Box::pin(async move {
                svc.trace_v2(args, concat!("/api/v2/public/", $path),
                    &[$(($required, $rt),)* $(($optional, $ot)),*]).await
            }),
        }
    };
}

pub const TRACE_COMMANDS: &[CommandDescriptor] = &[
    v2!("servers", "servers", "List monitored servers.", [], []),
    v2!("libraries", "libraries", "List indexed libraries.", [], []),
    v2!(
        "streams", "streams",
        "Active streams, optionally summary only.",
        [],
        ["server_id" => StringParam,
         "summary" => Boolean]
    ),
    v2!(
        "violations", "violations",
        "Violations by server, user, rule, severity or time.",
        [],
        ["cursor" => StringParam,
         "page_size" => Integer,
         "server_id" => StringParam,
         "user_id" => StringParam,
         "server_user_id" => StringParam,
         "rule_id" => StringParam,
         "severity" => StringParam,
         "acknowledged" => Boolean,
         "since" => StringParam,
         "until" => StringParam]
    ),
    v2!("violation", "violations/{id}", "Violation details by UUID.", ["id" => StringParam], []),
    v2!(
        "history", "history",
        "Session history by user, server, media or time.",
        [],
        ["cursor" => StringParam,
         "page_size" => Integer,
         "user_id" => StringParam,
         "server_id" => StringParam,
         "media_id" => StringParam,
         "rating_key" => StringParam,
         "imdb_id" => StringParam,
         "tmdb_id" => Integer,
         "tvdb_id" => Integer,
         "media_type" => StringParam,
         "watched" => Boolean,
         "since" => StringParam,
         "until" => StringParam]
    ),
    v2!(
        "users", "users",
        "List identities, optionally including removed accounts.",
        [],
        ["cursor" => StringParam,
         "page_size" => Integer,
         "include_removed" => Boolean]
    ),
    v2!("user", "users/{id}", "User details by identity UUID.", ["id" => StringParam], []),
    v2!(
        "user_stats", "users/{id}/stats",
        "Playback stats by identity UUID.",
        ["id" => StringParam],
        []
    ),
    v2!(
        "user_history", "users/{id}/history",
        "Playback history by identity UUID.",
        ["id" => StringParam],
        ["cursor" => StringParam,
         "page_size" => Integer]
    ),
    v2!(
        "media", "media/{ref}",
        "Media details by UUID or provider ref (movie:tmdb:584).",
        ["ref" => StringParam],
        []
    ),
    v2!(
        "media_children", "media/{ref}/children",
        "Children by media UUID or provider ref.",
        ["ref" => StringParam],
        []
    ),
    v2!(
        "media_stats", "media/{ref}/stats",
        "Playback totals by media UUID or provider ref.",
        ["ref" => StringParam],
        []
    ),
    v2!(
        "media_history", "media/{ref}/history",
        "Playback history by media UUID or provider ref.",
        ["ref" => StringParam],
        ["cursor" => StringParam,
         "page_size" => Integer]
    ),
    v2!(
        "media_watchers", "media/{ref}/watchers",
        "Watchers by media ref; window all_time, last_7 or last_30.",
        ["ref" => StringParam],
        ["window" => StringParam,
         "server_id" => StringParam]
    ),
    v2!(
        "recently_added", "recently-added",
        "Recent additions, optionally including removed records.",
        [],
        ["cursor" => StringParam,
         "page_size" => Integer,
         "server_id" => StringParam,
         "library_id" => StringParam,
         "media_type" => StringParam,
         "include_removed" => Boolean]
    ),
    v2!(
        "watched_media", "watched-media",
        "Watched movie, show or episode rollups; min_state watched or partial.",
        ["media_type" => StringParam],
        ["user_id" => StringParam,
         "server_id" => StringParam,
         "min_state" => StringParam,
         "cursor" => StringParam,
         "page_size" => Integer]
    ),
    v2!(
        "top_media", "top-media",
        "Top movie or show rankings by plays, watch_time or viewers (1–365 days).",
        ["media_type" => StringParam],
        ["days" => Integer,
         "server_id" => StringParam,
         "sort" => StringParam,
         "cursor" => StringParam,
         "page_size" => Integer]
    ),
    read(
        "trace_health",
        "Tracearr public health/status.",
        &[],
        &[],
        handle_health,
    ),
    read(
        "trace_stats",
        "Tracearr aggregate public stats.",
        &[],
        &[],
        handle_stats,
    ),
    read(
        "trace_today",
        "Tracearr today's public stats; optional timezone.",
        &["timezone"],
        &[("timezone", StringParam)],
        handle_today,
    ),
    read(
        "trace_activity",
        "Tracearr activity buckets; optional period week/month/year.",
        &["period"],
        &[("period", StringParam)],
        handle_activity,
    ),
    read(
        "trace_streams",
        "Tracearr active streams; optional summary=true.",
        &["summary"],
        &[("summary", Boolean)],
        handle_streams,
    ),
    read(
        "trace_users",
        "Tracearr users; optional page/pageSize.",
        &["page", "page_size"],
        &[("page", Integer), ("page_size", Integer)],
        handle_users,
    ),
    read(
        "trace_violations",
        "Tracearr violations; optional page/pageSize.",
        &["page", "page_size"],
        &[("page", Integer), ("page_size", Integer)],
        handle_violations,
    ),
    read(
        "trace_history",
        "Tracearr session history; optional page/pageSize.",
        &["page", "page_size"],
        &[("page", Integer), ("page_size", Integer)],
        handle_history,
    ),
    CommandDescriptor {
        name: "trace_terminate_stream",
        capability: Capability::Trace,
        description: "terminate an active Tracearr stream by --id. DESTRUCTIVE — by default on MCP \
             the connected client is elicited for confirmation before this runs.",
        required_scope: WRITE_SCOPE,
        required_params: &["service", "id"],
        optional_params: &["reason"],
        destructive: true,
        mutates: true,
        typed_params: &[("id", StringParam), ("reason", StringParam)],
        handler: handle_terminate,
    },
];

const fn read(
    name: &'static str,
    description: &'static str,
    optional_params: &'static [&'static str],
    typed_params: &'static [(&'static str, crate::actions::registry::ParamType)],
    handler: crate::actions::registry::CommandHandler,
) -> CommandDescriptor {
    CommandDescriptor {
        name,
        capability: Capability::Trace,
        description,
        required_scope: READ_SCOPE,
        required_params: &["service"],
        optional_params,
        destructive: false,
        mutates: false,
        typed_params,
        handler,
    }
}

fn handle_health<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.trace_health(&string_arg(args, "service")?).await })
}

fn handle_stats<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move { svc.trace_stats(&string_arg(args, "service")?).await })
}

fn handle_today<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.trace_today(
            &string_arg(args, "service")?,
            optional_string(args, "timezone")?.as_deref(),
        )
        .await
    })
}

fn handle_activity<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.trace_activity(
            &string_arg(args, "service")?,
            optional_string(args, "period")?.as_deref(),
        )
        .await
    })
}

fn handle_streams<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.trace_streams(&string_arg(args, "service")?, bool_arg(args, "summary")?)
            .await
    })
}

fn handle_users<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.trace_users(
            &string_arg(args, "service")?,
            optional_i64(args, "page")?,
            optional_i64(args, "page_size")?,
        )
        .await
    })
}

fn handle_violations<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.trace_violations(
            &string_arg(args, "service")?,
            optional_i64(args, "page")?,
            optional_i64(args, "page_size")?,
        )
        .await
    })
}

fn handle_history<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.trace_history(
            &string_arg(args, "service")?,
            optional_i64(args, "page")?,
            optional_i64(args, "page_size")?,
        )
        .await
    })
}

fn handle_terminate<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.trace_terminate_stream(
            &string_arg(args, "service")?,
            &string_arg(args, "id")?,
            optional_string(args, "reason")?.as_deref(),
        )
        .await
    })
}

#[cfg(test)]
#[path = "trace_tests.rs"]
mod tests;
