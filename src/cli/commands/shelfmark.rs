//! Shelfmark CLI argument parsing.
use crate::{actions::curated_command, cli::command::Command, config::ServiceKind};
use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};

pub const VERBS: &[(&str, &str)] = &[
    ("stats", "shelfmark_stats"),
    ("queue", "shelfmark_queue"),
    ("active", "shelfmark_active"),
    ("providers", "shelfmark_providers"),
    ("search", "shelfmark_search"),
    ("requests", "shelfmark_requests"),
    ("cancel", "shelfmark_cancel"),
    ("add-request", "shelfmark_add_request"),
];
pub fn parse(kind: ServiceKind, verb: &str, rest: &[String]) -> Result<Option<Command>> {
    let Some((_, action)) = VERBS.iter().find(|(v, _)| *v == verb) else {
        return Ok(None);
    };
    let descriptor = curated_command(action).ok_or_else(|| anyhow!("unknown command"))?;
    let mut params = json!({"service":kind.as_str()});
    let mut args = rest.iter();
    while let Some(flag) = args.next() {
        let key = flag
            .strip_prefix("--")
            .ok_or_else(|| anyhow!("unexpected argument {flag}"))?
            .replace('-', "_");
        if key == "service"
            || (!descriptor.required_params.contains(&key.as_str())
                && !descriptor.optional_params.contains(&key.as_str()))
        {
            bail!("{verb} does not accept {flag}");
        }
        if params.get(&key).is_some() {
            bail!("duplicate {flag}");
        }
        let val = args
            .next()
            .filter(|v| !v.starts_with("--"))
            .ok_or_else(|| anyhow!("{flag} requires a value"))?;
        params[&key] = if matches!(key.as_str(), "limit" | "page" | "offset") {
            json!(val.parse::<i64>()?)
        } else {
            Value::String(val.clone())
        };
    }
    for &key in descriptor.required_params {
        if params.get(key).is_none() {
            bail!("{verb} requires --{}", key.replace('_', "-"));
        }
    }
    Ok(Some(Command::Curated { action, params }))
}
