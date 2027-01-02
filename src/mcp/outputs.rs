//! MCP output contracts. Structured content uses an object envelope so array,
//! scalar, and null upstream responses remain lossless and MCP-compatible.
//! Historical compact JSON text remains available unchanged.

use serde_json::{Map, Value, json};

use crate::{
    config::ServiceKind,
    openapi::{self, BodyEncoding, OperationSpec},
    server::AppState,
};

use super::atomic::{fragment, resolve_refs};

fn object(properties: Value, required: &[&str]) -> Value {
    json!({"type":"object","properties":properties,"required":required,"additionalProperties":false})
}

fn array(items: Value) -> Value {
    json!({"type":"array","items":items})
}
fn string() -> Value {
    json!({"type":"string"})
}
fn boolean() -> Value {
    json!({"type":"boolean"})
}
fn integer() -> Value {
    json!({"type":"integer"})
}
fn nullable_number() -> Value {
    json!({"type":["number","null"]})
}

/// A legitimately unconstrained JSON result (raw provider payload or script).
/// The envelope is still strongly shaped; this applies only to that value.
fn native_json(description: &str) -> Value {
    json!({"type":["object","array","string","number","boolean","null"],"description":description})
}

fn envelope(success: Value, definitions: Map<String, Value>) -> Value {
    let mut schema = json!({
        "type":"object",
        "oneOf":[
            object(json!({"result":success}), &["result"]),
            object(json!({"truncated":{"const":true},"reason":string(),"partial":string()}), &["truncated","reason"]),
            object(json!({"declined":{"const":true},"action":string(),"note":string()}), &["declined","action","note"]),
            object(json!({"error":object(json!({"class":string(),"reason":string(),"hint":string()}),&["class","reason","hint"])}), &["error"]),
            object(json!({"schemaMismatch":{"const":true},"payloadJson":string(),"reason":string()}), &["schemaMismatch","payloadJson","reason"]),
        ]
    });
    if !definitions.is_empty() {
        schema["$defs"] = Value::Object(definitions);
    }
    schema
}

pub(super) fn codemode_schema() -> Value {
    let call = object(
        json!({"action":string(),"ok":boolean(),"error":{"type":["string","null"]},"delivered":boolean(),"elapsed_ms":integer()}),
        &["action", "ok", "error", "delivered", "elapsed_ms"],
    );
    // Code Mode may add truncation metadata as it fits logs/results into its own
    // budget. Keep those optional extensions and the opaque script result.
    let result = json!({
        "type":"object",
        "properties":{
            "result":native_json("Result of arbitrary bounded script."),
            "calls":array(json!({"oneOf":[call,object(json!({"truncated_calls":{"type":"integer","minimum":1}}), &["truncated_calls"])]})),
            "logs":array(string()),
            "artifacts":array(object(json!({"path":string(),"ok":boolean(),"error":{"type":["string","null"]},"delivered":boolean()}), &["path","ok","error","delivered"])),
            "artifactsRunId":string()
        },
        "required":["result","calls","logs","artifacts"],
        "additionalProperties":true,
    });
    envelope(result, Map::new())
}

pub(super) fn flat_schema() -> Value {
    envelope(
        native_json(
            "Action-dispatched legacy service result; select atomic mode for per-operation response types.",
        ),
        Map::new(),
    )
}

fn binary_response() -> Value {
    object(
        json!({"status":integer(),"mediaType":string(),"contentDisposition":{"type":["string","null"]},"base64":{"type":"string","contentEncoding":"base64"}}),
        &["status", "mediaType", "contentDisposition", "base64"],
    )
}

fn empty_response() -> Value {
    object(
        json!({"ok":{"const":true},"status":integer()}),
        &["ok", "status"],
    )
}

/// Response alternatives are generated from all successful representations,
/// taking into account the transport's exact binary/empty response wrappers
/// plus possible text when the server negotiates a text/XML content type.
pub(super) fn operation_schema(kind: ServiceKind, op: &OperationSpec) -> Value {
    let mut definitions = Map::new();
    let mut variants = vec![empty_response(), binary_response(), string()];
    if op.responses.is_empty() {
        variants.push(native_json(
            "No successful response representation is declared by the provider.",
        ));
    }
    for repr in op.responses {
        match repr.encoding {
            BodyEncoding::Json => {
                let mut schema = fragment(repr.schema);
                if schema == json!({}) || schema == json!(true) {
                    schema = native_json(
                        "Provider declares no response shape for this successful representation.",
                    );
                }
                resolve_refs(kind, &mut schema, &mut definitions);
                if !variants.contains(&schema) {
                    variants.push(schema);
                }
            }
            BodyEncoding::Text
            | BodyEncoding::FormUrlEncoded
            | BodyEncoding::Binary
            | BodyEncoding::Multipart => {}
        }
    }
    envelope(json!({"anyOf":variants}), definitions)
}

/// The existing hand-modeled API types include the service's documented wire
/// fields. Move local definitions to the envelope root so refs remain valid.
fn model_schema<T: schemars::JsonSchema>() -> Value {
    serde_json::to_value(schemars::schema_for!(T)).expect("model schema serializes")
}

// Normalized curated response shapes. Where handlers simply pass through a
// vendor payload, the result is explicitly dynamic rather than an invented
// guarantee about the upstream version or installed extensions.
pub(super) fn action_schema(kind: ServiceKind, action: &str) -> Value {
    let loose = native_json(
        "Native upstream JSON response; exact fields depend on installed provider version.",
    );
    let id = string();
    let title = native_json("Provider title; null when absent.");
    let lib = object(
        json!({"id":id,"title":title,"type":loose}),
        &["id", "title", "type"],
    );
    let item = object(
        json!({"id":id,"title":title,"type":loose,"description":loose,"year":loose,"duration_seconds":nullable_number()}),
        &[
            "id",
            "title",
            "type",
            "description",
            "year",
            "duration_seconds",
        ],
    );
    let progress = object(
        json!({"position_seconds":nullable_number(),"duration_seconds":nullable_number(),"finished":{"type":["boolean","null"]}}),
        &["position_seconds", "duration_seconds", "finished"],
    );
    use crate::models::{bazarr, qbittorrent, sabnzbd, tautulli, tracearr};
    let mut result = match action {
        "trace_health" => model_schema::<tracearr::HealthResponse>(),
        "trace_stats" => model_schema::<tracearr::StatsResponse>(),
        "trace_today" => model_schema::<tracearr::StatsTodayResponse>(),
        "trace_activity" => model_schema::<tracearr::ActivityResponse>(),
        "trace_streams" => model_schema::<tracearr::StreamsResponse>(),
        "trace_users" => model_schema::<tracearr::UsersResponse>(),
        "trace_violations" => model_schema::<tracearr::ViolationsResponse>(),
        "trace_history" => model_schema::<tracearr::HistoryResponse>(),
        "trace_terminate_stream" => {
            // Tracearr returns the raw object, discriminated by success, not
            // the externally tagged Rust enum used for internal decoding.
            let arm = |mut schema: Value, success: bool| {
                schema
                    .as_object_mut()
                    .expect("model schema is an object")
                    .remove("$schema");
                schema["properties"]["success"] = json!({"const":success});
                schema["required"] = json!(["success"]);
                schema
            };
            json!({"oneOf":[
                arm(model_schema::<tracearr::TerminateStreamResponse>(),true),
                arm(model_schema::<tracearr::TerminateStreamErrorResponse>(),false)
            ]})
        }
        "subtitles_status" => model_schema::<bazarr::SystemStatus>(),
        "subtitles_movies" => model_schema::<bazarr::MoviesGetResponse>(),
        "subtitles_wanted_episodes" => model_schema::<bazarr::WantedEpisodesResponse>(),
        "subtitles_wanted_movies" => model_schema::<bazarr::WantedMoviesResponse>(),
        "subtitles_languages" => model_schema::<Vec<bazarr::Language>>(),
        "stats_activity" => model_schema::<tautulli::GetActivityData>(),
        "stats_history" => model_schema::<tautulli::GetHistoryData>(),
        "stats_users" => model_schema::<Vec<tautulli::TautulliUserRow>>(),
        "stats_libraries" => model_schema::<Vec<tautulli::LibraryNameRow>>(),
        "download_queue" if kind == ServiceKind::Qbittorrent => {
            model_schema::<Vec<qbittorrent::TorrentInfo>>()
        }
        "service_status" if kind == ServiceKind::Sabnzbd => {
            model_schema::<sabnzbd::VersionResponse>()
        }
        "service_status" if kind == ServiceKind::Tracearr => {
            model_schema::<tracearr::HealthResponse>()
        }
        "service_status" if kind == ServiceKind::Bazarr => model_schema::<bazarr::SystemStatus>(),

        "player_capabilities" => object(
            json!({"kind":string(),"libraries":boolean(),"search":boolean(),"item":boolean(),"progress":boolean(),"set_progress":boolean(),"episode_id":boolean(),"requires_user_token":boolean(),"progress_unit":{"const":"seconds"}}),
            &[
                "kind",
                "libraries",
                "search",
                "item",
                "progress",
                "set_progress",
                "episode_id",
                "requires_user_token",
                "progress_unit",
            ],
        ),
        "player_libraries" => object(
            json!({"service":string(),"kind":string(),"libraries":array(lib)}),
            &["service", "kind", "libraries"],
        ),
        "player_search" => object(
            json!({"service":string(),"kind":string(),"items":array(item)}),
            &["service", "kind", "items"],
        ),
        "player_item" => object(
            json!({"service":string(),"kind":string(),"item":item}),
            &["service", "kind", "item"],
        ),
        "player_progress" => object(
            json!({"service":string(),"kind":string(),"id":string(),"episode_id":{"type":["string","null"]},"progress":progress}),
            &["service", "kind", "id", "episode_id", "progress"],
        ),
        "player_set_progress" if kind == ServiceKind::Jellyfin => object(
            json!({"service":string(),"kind":string(),"id":string(),"progress":progress}),
            &["service", "kind", "id", "progress"],
        ),
        "player_set_progress" if kind == ServiceKind::Audiobookshelf => object(
            json!({"ok":{"const":true},"id":string(),"episode_id":{"type":["string","null"]}}),
            &["ok", "id", "episode_id"],
        ),
        "download_queue" if kind == ServiceKind::Sabnzbd => {
            object(json!({"slots":array(json!({"type":"object"}))}), &["slots"])
        }
        "download_queue" if kind == ServiceKind::Metube => object(
            json!({"queue":array(json!({"type":"object"})),"pending":array(json!({"type":"object"}))}),
            &["queue", "pending"],
        ),
        "download_history" if kind == ServiceKind::Sabnzbd => object(
            json!({"slots":array(json!({"type":"object"})),"noofslots":loose,"ppslots":loose}),
            &["slots", "noofslots", "ppslots"],
        ),
        "download_pause" | "download_resume" | "download_remove"
            if kind == ServiceKind::Qbittorrent =>
        {
            object(
                json!({"submitted":{"const":true},"status":integer(),"note":string()}),
                &["submitted", "status", "note"],
            )
        }
        "help" => object(json!({"help":string()}), &["help"]),
        "codemode" | "snippet_run" => return codemode_schema(),
        _ => loose,
    };
    if action == "service_status"
        && !matches!(
            kind,
            ServiceKind::Sabnzbd | ServiceKind::Tracearr | ServiceKind::Bazarr
        )
    {
        // Where the standard status endpoint is part of the generated API,
        // use its real response representation data.
        if let Some(op) = openapi::operations_for_kind(kind)
            .iter()
            .find(|op| op.is_read() && op.path == kind.default_status_path())
        {
            return operation_schema(kind, op);
        }
        result = native_json(
            "Provider status response, including native JSON or transport status wrapper.",
        );
    }
    let mut definitions = Map::new();
    if let Some(object) = result.as_object_mut() {
        object.remove("$schema");
        if let Some(Value::Object(defs)) = object.remove("$defs") {
            definitions = defs;
        }
    }
    envelope(result, definitions)
}

/// Select the same schema used for the advertised atomic operation after the
/// caller-supplied route has been normalized by the existing dispatch gate.
pub(super) fn schema_for_call(
    state: &AppState,
    service: &str,
    action: &str,
    args: &Value,
) -> Value {
    if service == "yarr" || matches!(action, "codemode" | "snippet_run") {
        return codemode_schema();
    }
    let Ok(Some(kind)) = state.service.kind_of(service) else {
        return flat_schema();
    };
    if action == "op" {
        if let Some(op) = args
            .get("op")
            .and_then(Value::as_str)
            .and_then(|name| openapi::find_operation(kind, name))
        {
            return operation_schema(kind, op);
        }
        return flat_schema();
    }
    action_schema(kind, action)
}

#[cfg(test)]
#[path = "outputs_tests.rs"]
mod tests;
