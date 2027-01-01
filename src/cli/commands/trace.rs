//! CLI parse module for Tracearr curated commands.

use anyhow::{Result, anyhow};
use serde_json::{Map, Value, json};

use crate::actions::curated_command;
use crate::capability::Capability;
use crate::cli::command::Command;
use crate::config::ServiceKind;

pub const VERBS: &[(&str, &str)] = &[
    ("v2-servers", "trace_v2_servers"),
    ("v2-libraries", "trace_v2_libraries"),
    ("v2-streams", "trace_v2_streams"),
    ("v2-violations", "trace_v2_violations"),
    ("v2-violation", "trace_v2_violation"),
    ("v2-history", "trace_v2_history"),
    ("v2-users", "trace_v2_users"),
    ("v2-user", "trace_v2_user"),
    ("v2-user-stats", "trace_v2_user_stats"),
    ("v2-user-history", "trace_v2_user_history"),
    ("v2-media", "trace_v2_media"),
    ("v2-media-children", "trace_v2_media_children"),
    ("v2-media-stats", "trace_v2_media_stats"),
    ("v2-media-history", "trace_v2_media_history"),
    ("v2-media-watchers", "trace_v2_media_watchers"),
    ("v2-recently-added", "trace_v2_recently_added"),
    ("v2-watched-media", "trace_v2_watched_media"),
    ("v2-top-media", "trace_v2_top_media"),
    ("health", "trace_health"),
    ("stats", "trace_stats"),
    ("today", "trace_today"),
    ("activity", "trace_activity"),
    ("streams", "trace_streams"),
    ("users", "trace_users"),
    ("violations", "trace_violations"),
    ("history", "trace_history"),
    ("terminate-stream", "trace_terminate_stream"),
];

pub fn parse(kind: ServiceKind, verb: &str, rest: &[String]) -> Result<Option<Command>> {
    let Some(action) = resolve(verb)? else {
        return Ok(None);
    };
    if action.starts_with("trace_v2_") {
        return parse_v2(kind, action, rest).map(Some);
    }
    match verb {
        "today" => {
            parse_optional_string(kind, action, verb, rest, "--timezone", "timezone").map(Some)
        }
        "activity" => {
            parse_optional_string(kind, action, verb, rest, "--period", "period").map(Some)
        }
        "streams" => parse_streams(kind, action, rest).map(Some),
        "users" | "violations" | "history" => parse_paged(kind, action, verb, rest).map(Some),
        "terminate-stream" => parse_terminate(kind, action, rest).map(Some),
        _ => parse_simple(kind, action, verb, rest).map(Some),
    }
}

fn parse_simple(
    kind: ServiceKind,
    action: &'static str,
    verb: &str,
    rest: &[String],
) -> Result<Command> {
    if let Some(extra) = rest.first() {
        return Err(anyhow!("{verb} does not accept argument `{extra}`"));
    }
    Ok(Command::Curated {
        action,
        params: Value::Object(base_params(kind)),
    })
}

fn parse_optional_string(
    kind: ServiceKind,
    action: &'static str,
    verb: &str,
    rest: &[String],
    flag: &str,
    key: &str,
) -> Result<Command> {
    let mut params = base_params(kind);
    let mut i = 0;
    while i < rest.len() {
        if rest[i] == flag {
            params.insert(key.into(), json!(take_value(rest, &mut i, flag)?));
        } else {
            return Err(anyhow!("{verb} does not accept argument `{}`", rest[i]));
        }
        i += 1;
    }
    Ok(Command::Curated {
        action,
        params: Value::Object(params),
    })
}

fn parse_streams(kind: ServiceKind, action: &'static str, rest: &[String]) -> Result<Command> {
    let mut params = base_params(kind);
    for arg in rest {
        match arg.as_str() {
            "--summary" => {
                params.insert("summary".into(), json!(true));
            }
            other => return Err(anyhow!("streams does not accept argument `{other}`")),
        }
    }
    Ok(Command::Curated {
        action,
        params: Value::Object(params),
    })
}

fn parse_paged(
    kind: ServiceKind,
    action: &'static str,
    verb: &str,
    rest: &[String],
) -> Result<Command> {
    let mut params = base_params(kind);
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--page" => {
                params.insert("page".into(), json!(take_value(rest, &mut i, "--page")?));
            }
            "--page-size" => {
                params.insert(
                    "page_size".into(),
                    json!(take_value(rest, &mut i, "--page-size")?),
                );
            }
            other => return Err(anyhow!("{verb} does not accept argument `{other}`")),
        }
        i += 1;
    }
    Ok(Command::Curated {
        action,
        params: Value::Object(params),
    })
}

fn parse_terminate(kind: ServiceKind, action: &'static str, rest: &[String]) -> Result<Command> {
    let mut params = base_params(kind);
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--id" => {
                params.insert("id".into(), json!(take_value(rest, &mut i, "--id")?));
            }
            "--reason" => {
                params.insert(
                    "reason".into(),
                    json!(take_value(rest, &mut i, "--reason")?),
                );
            }
            other => {
                return Err(anyhow!(
                    "terminate-stream does not accept argument `{other}`"
                ));
            }
        }
        i += 1;
    }
    if !params.contains_key("id") {
        return Err(anyhow!("terminate-stream requires --id"));
    }
    Ok(Command::Curated {
        action,
        params: Value::Object(params),
    })
}

fn base_params(kind: ServiceKind) -> Map<String, Value> {
    let mut params = Map::new();
    params.insert("service".into(), json!(kind.as_str()));
    params
}

fn take_value(rest: &[String], i: &mut usize, flag: &str) -> Result<String> {
    *i += 1;
    rest.get(*i)
        .filter(|v| !v.starts_with("--"))
        .cloned()
        .ok_or_else(|| anyhow!("{flag} requires a value"))
}

fn resolve(verb: &str) -> Result<Option<&'static str>> {
    let Some((_, action)) = VERBS.iter().find(|(cli_verb, _)| *cli_verb == verb) else {
        return Ok(None);
    };
    curated_command(action)
        .filter(|cmd| cmd.capability == Capability::Trace)
        .map(|cmd| Some(cmd.name))
        .ok_or_else(|| anyhow!("internal: verb `{verb}` has no Trace descriptor"))
}

fn parse_v2(kind: ServiceKind, action: &'static str, rest: &[String]) -> Result<Command> {
    use crate::actions::registry::ParamType;
    let command = curated_command(action).ok_or_else(|| anyhow!("unknown action {action}"))?;
    let mut params = base_params(kind);
    let mut i = 0;
    while i < rest.len() {
        let flag = &rest[i];
        let &(key, ty) = command
            .typed_params
            .iter()
            .find(|(name, _)| flag == &format!("--{}", name.replace('_', "-")))
            .ok_or_else(|| anyhow!("{action} does not accept argument {flag}"))?;
        let value = take_value(rest, &mut i, flag)?;
        let typed = match ty {
            ParamType::String => json!(value),
            ParamType::Integer => json!(value.parse::<i64>()?),
            ParamType::Boolean => json!(value.parse::<bool>()?),
            _ => return Err(anyhow!("unexpected type for {flag}")),
        };
        if params.insert(key.into(), typed).is_some() {
            return Err(anyhow!("duplicate {flag}"));
        }
        i += 1;
    }
    for key in command.required_params {
        if !params.contains_key(*key) {
            return Err(anyhow!("{} requires --{}", action, key.replace('_', "-")));
        }
    }
    Ok(Command::Curated {
        action,
        params: Value::Object(params),
    })
}

#[cfg(test)]
#[path = "trace_tests.rs"]
mod tests;
