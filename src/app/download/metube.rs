//! Portable MeTube downloader operations, mapped only where upstream semantics
//! agree. Native MeTube methods remain available independently.
use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};

use crate::{app::YarrService, config::ServiceConfig};

const QUEUE_FIELDS: &[&str] = &[
    "id",
    "title",
    "status",
    "percent",
    "speed",
    "eta",
    "size",
    "duration",
    "timestamp",
    "download_type",
    "format",
    "quality",
];

/// Reject malformed/incomplete snapshots instead of guessing whether a target
/// belongs to queue, pending, or done. Exact IDs must occur in just one state.
fn rows<'a>(history: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
    let rows = history
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("MeTube history is missing the {key} array"))?;
    if rows
        .iter()
        .any(|row| row.get("id").and_then(Value::as_str).is_none())
    {
        bail!("MeTube history contains a malformed {key} item");
    }
    Ok(rows)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ItemState {
    Queue,
    Pending,
    Done,
}
fn state(history: &Value, id: &str) -> Result<ItemState> {
    let mut found = None;
    for (key, item_state) in [
        ("queue", ItemState::Queue),
        ("pending", ItemState::Pending),
        ("done", ItemState::Done),
    ] {
        for row in rows(history, key)? {
            if row.get("id").and_then(Value::as_str) == Some(id)
                && found.replace(item_state).is_some()
            {
                bail!("MeTube history contains an ambiguous item ID; no action taken");
            }
        }
    }
    found.ok_or_else(|| {
        anyhow!("MeTube item ID not found; inspect download_queue or metube_history")
    })
}

pub(super) async fn queue(svc: &YarrService, config: &ServiceConfig) -> Result<Value> {
    let history = svc.metube_history(&config.name).await?;
    // Omit raw yt-dlp metadata/options and video credentials.
    Ok(json!({
        "queue":crate::yarr::slim(Value::Array(rows(&history, "queue")?.clone()), QUEUE_FIELDS),
        "pending":crate::yarr::slim(Value::Array(rows(&history, "pending")?.clone()), QUEUE_FIELDS),
    }))
}

pub(super) async fn add(svc: &YarrService, config: &ServiceConfig, url: &str) -> Result<Value> {
    // Exact existing URL validation and upstream default policy.
    svc.metube_add(&config.name, url, None, None, None, false)
        .await
}

pub(super) async fn resume(
    svc: &YarrService,
    config: &ServiceConfig,
    id: Option<&str>,
) -> Result<Value> {
    let id = id.ok_or_else(|| {
        anyhow!("MeTube resume requires one pending item ID; resume-all is unsupported")
    })?;
    validate_id(id)?;
    let history = svc.metube_history(&config.name).await?;
    if state(&history, id)? != ItemState::Pending {
        bail!("MeTube resume supports pending items only; no action taken");
    }
    svc.metube_start(&config.name, id).await?;
    Ok(
        json!({"submitted":true,"note":"MeTube accepted start; verify item state with download_queue"}),
    )
}

pub(super) async fn remove(
    svc: &YarrService,
    config: &ServiceConfig,
    id: &str,
    delete_files: bool,
) -> Result<Value> {
    if delete_files {
        bail!("MeTube does not support portable file deletion; no action taken");
    }
    validate_id(id)?;
    let history = svc.metube_history(&config.name).await?;
    if state(&history, id)? == ItemState::Done {
        // MeTube can ignore delete_files=false for completed entries if
        // DELETE_FILE_ON_TRASHCAN=true. Never route portable remove to clear.
        bail!(
            "MeTube completed history cannot be removed safely via download_remove; native metube_clear may delete files depending on server settings"
        );
    }
    svc.metube_cancel(&config.name, id).await?;
    Ok(
        json!({"submitted":true,"note":"MeTube accepted cancel; verify item state with download_queue"}),
    )
}

fn validate_id(id: &str) -> Result<()> {
    if id.trim().is_empty()
        || id.len() > 1024
        || id.chars().any(char::is_control)
        || id.eq_ignore_ascii_case("all")
    {
        bail!("a single exact MeTube item ID is required");
    }
    Ok(())
}

#[cfg(test)]
#[path = "metube_tests.rs"]
mod tests;
