//! Audiobookshelf CLI argument parser.
use crate::{
    actions::curated_command, capability::Capability, cli::command::Command, config::ServiceKind,
};
use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};
pub const VERBS: &[(&str, &str)] = &[
    ("libraries", "abs_libraries"),
    ("items", "abs_items"),
    ("search", "abs_search"),
    ("item", "abs_item"),
    ("in-progress", "abs_in_progress"),
    ("progress", "abs_progress"),
    ("set-progress", "abs_set_progress"),
];
pub fn parse(kind: ServiceKind, verb: &str, rest: &[String]) -> Result<Option<Command>> {
    let Some((_, action)) = VERBS.iter().find(|(v, _)| *v == verb) else {
        return Ok(None);
    };
    let descriptor = curated_command(action)
        .filter(|d| d.capability == Capability::Audiobookshelf)
        .ok_or_else(|| anyhow!("missing Audiobookshelf descriptor"))?;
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
#[path = "audiobookshelf_tests.rs"]
mod tests;
