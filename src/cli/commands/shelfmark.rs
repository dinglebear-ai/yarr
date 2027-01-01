//! Shelfmark CLI argument parsing.
use crate::{
    actions::{curated_command, registry::ParamType},
    cli::command::Command,
    config::ServiceKind,
};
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
    ("health", "shelfmark_health"),
    ("config", "shelfmark_config"),
    ("metadata-config", "shelfmark_metadata_config"),
    ("field-options", "shelfmark_field_options"),
    ("book", "shelfmark_book"),
    ("book-targets", "shelfmark_book_targets"),
    ("book-targets-batch", "shelfmark_book_targets_batch"),
    ("book-target-set", "shelfmark_book_target_set"),
    ("queue-order", "shelfmark_queue_order"),
    ("retry", "shelfmark_retry"),
    ("priority", "shelfmark_priority"),
    ("reorder", "shelfmark_reorder"),
    ("activity", "shelfmark_activity"),
    ("history", "shelfmark_history"),
    ("dismiss", "shelfmark_dismiss"),
    ("dismiss-many", "shelfmark_dismiss_many"),
    ("clear-history", "shelfmark_clear_history"),
    ("request-policy", "shelfmark_request_policy"),
    ("cancel-request", "shelfmark_cancel_request"),
    ("request-counts", "shelfmark_request_counts"),
    ("release-sources", "shelfmark_release_sources"),
    ("releases", "shelfmark_releases"),
    ("source-record", "shelfmark_source_record"),
    ("release-inspect", "shelfmark_release_inspect"),
    ("download-release", "shelfmark_download_release"),
    ("cross-format", "shelfmark_cross_format"),
    (
        "cross-format-tags-preview",
        "shelfmark_cross_format_tags_preview",
    ),
    (
        "cross-format-tags-apply",
        "shelfmark_cross_format_tags_apply",
    ),
    ("series-gaps", "shelfmark_series_gaps"),
    ("batch-requests", "shelfmark_batch_requests"),
    ("admin-requests", "shelfmark_admin_requests"),
    ("approve-request", "shelfmark_approve_request"),
    ("reject-request", "shelfmark_reject_request"),
    ("reopen-request", "shelfmark_reopen_request"),
    ("series-gap-requests", "shelfmark_series_gap_requests"),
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
        let kind = descriptor
            .typed_params
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, ty)| *ty);
        params[&key] = match kind {
            Some(ParamType::Integer) => json!(val.parse::<i64>()?),
            Some(ParamType::Boolean) => json!(val.parse::<bool>()?),
            Some(ParamType::StringArray) => json!(serde_json::from_str::<Vec<String>>(val)?),
            Some(ParamType::IntegerArray) => json!(serde_json::from_str::<Vec<i64>>(val)?),
            _ => Value::String(val.clone()),
        };
    }
    for &key in descriptor.required_params {
        if params.get(key).is_none() {
            bail!("{verb} requires --{}", key.replace('_', "-"));
        }
    }
    Ok(Some(Command::Curated { action, params }))
}

#[cfg(test)]
#[path = "shelfmark_tests.rs"]
mod tests;
