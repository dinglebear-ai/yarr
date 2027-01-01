//! Shared media player CLI argument parser.
use crate::{actions::curated_command, cli::command::Command, config::ServiceKind};
use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};
pub const VERBS: &[(&str, &str)] = &[
    ("player-capabilities", "player_capabilities"),
    ("player-libraries", "player_libraries"),
    ("player-search", "player_search"),
    ("player-item", "player_item"),
    ("player-progress", "player_progress"),
    ("player-set-progress", "player_set_progress"),
];
pub fn parse(kind: ServiceKind, verb: &str, rest: &[String]) -> Result<Option<Command>> {
    let Some((_, action)) = VERBS.iter().find(|(v, _)| *v == verb) else {
        return Ok(None);
    };
    let descriptor = curated_command(action)
        .filter(|d| crate::app::player::supports_player_action(kind, d.name))
        .ok_or_else(|| anyhow!("player action unsupported for this provider"))?;
    let mut params = json!({"service":kind.as_str()});
    let mut iter = rest.iter();
    while let Some(flag) = iter.next() {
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
        let raw = iter
            .next()
            .filter(|v| !v.starts_with("--"))
            .ok_or_else(|| anyhow!("{flag} requires a value"))?;
        params[&key] = if matches!(
            key.as_str(),
            "limit" | "page" | "position_seconds" | "duration_seconds"
        ) {
            json!(
                raw.parse::<i64>()
                    .map_err(|_| anyhow!("{flag} requires an integer"))?
            )
        } else {
            Value::String(raw.clone())
        };
    }
    for &key in descriptor.required_params {
        if params.get(key).is_none() {
            bail!("{verb} requires --{}", key.replace('_', "-"));
        }
    }
    Ok(Some(Command::Curated {
        action: descriptor.name,
        params,
    }))
}
#[cfg(test)]
#[path = "player_tests.rs"]
mod tests;
