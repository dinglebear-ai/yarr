//! MeTube CLI commands.
use crate::{
    actions::curated_command, capability::Capability, cli::command::Command, config::ServiceKind,
};
use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};
pub const VERBS: &[(&str, &str)] = &[
    ("history", "metube_history"),
    ("formats", "metube_formats"),
    ("presets", "metube_presets"),
    ("subscriptions", "metube_subscriptions"),
    ("enqueue", "metube_add"),
    ("start", "metube_start"),
    ("cancel", "metube_cancel"),
    ("clear", "metube_clear"),
];
pub fn parse(kind: ServiceKind, verb: &str, rest: &[String]) -> Result<Option<Command>> {
    let Some((_, action)) = VERBS.iter().find(|(v, _)| *v == verb) else {
        return Ok(None);
    };
    let descriptor = curated_command(action)
        .filter(|d| d.capability == Capability::Metube)
        .ok_or_else(|| anyhow!("missing MeTube descriptor"))?;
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
        params[&key] = if key == "pending" {
            json!(true)
        } else {
            Value::String(
                iter.next()
                    .filter(|v| !v.starts_with("--"))
                    .ok_or_else(|| anyhow!("{flag} requires a value"))?
                    .clone(),
            )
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
#[path = "metube_tests.rs"]
mod tests;
