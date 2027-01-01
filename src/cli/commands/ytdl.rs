//! CLI flags for the curated Rytdl calls.
use crate::{
    actions::curated_command, capability::Capability, cli::command::Command, config::ServiceKind,
};
use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value, json};

pub const VERBS: &[(&str, &str)] = &[
    ("stats", "ytdl_stats"),
    ("search", "ytdl_search"),
    ("probe", "ytdl_probe"),
    ("download", "ytdl_download"),
];

pub fn parse(kind: ServiceKind, verb: &str, rest: &[String]) -> Result<Option<Command>> {
    let Some((_, action)) = VERBS.iter().find(|(v, _)| *v == verb) else {
        return Ok(None);
    };
    let descriptor = curated_command(action)
        .filter(|d| d.capability == Capability::Ytdl)
        .ok_or_else(|| anyhow!("missing YTDL command descriptor"))?;
    let mut params = Map::new();
    params.insert("service".into(), json!(kind.as_str()));
    let mut iter = rest.iter();
    while let Some(flag) = iter.next() {
        let key = match (verb, flag.as_str()) {
            ("stats" | "search", "--limit") => "limit",
            ("search", "--query") => "query",
            ("probe" | "download", "--url") => "url",
            ("download", "--mode") => "mode",
            ("download", "--audio-format") => "audio_format",
            ("download", "--max-height") => "max_height",
            ("download", "--use-archive") => "use_archive",
            _ => bail!("{verb} does not accept argument `{flag}`"),
        };
        if params.contains_key(key) {
            bail!("duplicate flag {flag}");
        }
        let value = if key == "use_archive" {
            json!(true)
        } else {
            let raw = iter
                .next()
                .filter(|s| !s.starts_with("--"))
                .ok_or_else(|| anyhow!("{flag} requires a value"))?;
            if matches!(key, "limit" | "max_height") {
                json!(
                    raw.parse::<i64>()
                        .map_err(|_| anyhow!("{flag} requires an integer"))?
                )
            } else {
                json!(raw)
            }
        };
        params.insert(key.into(), value);
    }
    for required in descriptor.required_params {
        if !params.contains_key(*required) {
            bail!("{verb} requires --{}", required.replace('_', "-"));
        }
    }
    Ok(Some(Command::Curated {
        action: descriptor.name,
        params: Value::Object(params),
    }))
}

#[cfg(test)]
#[path = "ytdl_tests.rs"]
mod tests;
