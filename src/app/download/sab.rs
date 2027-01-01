//! SABnzbd DownloadClient impl (C5).
//!
//! SABnzbd is a `?mode=` query API: every action is a GET on `/api` with a
//! `mode` query param plus `output=json` and the `apikey` (both injected by
//! [`query_get`](crate::yarr::query_get) — never `format!`'d into the path, so
//! a value like `"x&mode=delete"` cannot inject a second parameter, S6). All
//! requests therefore flow through `query_get` + `send_get`.
//!
//! Quirks (from the bead's FACT comment): `del_files=1` deletes the downloaded
//! data and defaults OFF; delete returns success even on PARTIAL failure, so the
//! removed `nzo_ids` must match the requested jobs.

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::app::YarrService;
use crate::config::ServiceConfig;
use crate::yarr::slim;

/// Base path for SABnzbd's query API.
const SAB_API: &str = "/api";

/// Fields kept for a slimmed queue slot — enough to identify a job and reason
/// about progress without the full per-slot payload.
const QUEUE_FIELDS: &[&str] = &[
    "nzo_id",
    "filename",
    "status",
    "percentage",
    "mb",
    "mbleft",
    "timeleft",
    "cat",
    "priority",
];

/// GET `/api?mode=queue&output=json` → unwrap `queue.slots`, slimmed.
pub(super) async fn queue(svc: &YarrService, config: &ServiceConfig) -> Result<Value> {
    let url = crate::yarr::query_get(config, SAB_API, &[("mode", "queue")])?;
    let mut raw = svc.client_ref().send_get(config, url, None).await?;
    // SABnzbd wraps the active queue under `{ "queue": { "slots": [...] } }`.
    let slots = raw
        .pointer_mut("/queue/slots")
        .filter(|v| v.is_array())
        .context("SABnzbd did not return queue.slots")?
        .take();
    Ok(json!({ "slots": slim(slots, QUEUE_FIELDS) }))
}

/// Preserve pagination and diagnostics without returning detailed stage logs.
pub(super) async fn history(
    svc: &YarrService,
    config: &ServiceConfig,
    start: i64,
    limit: i64,
    failed_only: bool,
) -> Result<Value> {
    const FIELDS: &[&str] = &[
        "nzo_id",
        "name",
        "status",
        "category",
        "bytes",
        "completed",
        "storage",
        "fail_message",
    ];
    let url = crate::yarr::query_get(
        config,
        SAB_API,
        &[
            ("mode", "history"),
            ("start", &start.to_string()),
            ("limit", &limit.to_string()),
            ("failed_only", if failed_only { "1" } else { "0" }),
        ],
    )?;
    let mut raw = svc.client_ref().send_get(config, url, None).await?;
    let slots = raw
        .pointer_mut("/history/slots")
        .filter(|v| v.is_array())
        .context("SABnzbd did not return history.slots")?
        .take();
    Ok(
        json!({"slots": slim(slots, FIELDS), "noofslots": raw["history"]["noofslots"], "ppslots": raw["history"]["ppslots"]}),
    )
}

/// GET `/api?mode=addurl&name=URL` → queue a new download from a URL/magnet/NZB.
pub(super) async fn add(svc: &YarrService, config: &ServiceConfig, url: &str) -> Result<Value> {
    let request = crate::yarr::query_get(config, SAB_API, &[("mode", "addurl"), ("name", url)])?;
    let raw = svc.client_ref().send_get(config, request, None).await?;
    confirm_mutation(&raw, None)?;
    Ok(raw)
}

/// GET `/api?mode=queue&name=pause[&value=NZO]` → pause one job, or pause-all.
pub(super) async fn pause(
    svc: &YarrService,
    config: &ServiceConfig,
    id: Option<&str>,
) -> Result<Value> {
    if let Some(id) = id {
        validate_ids(id)?;
    }
    let url = match id {
        Some(nzo) => crate::yarr::query_get(
            config,
            SAB_API,
            &[("mode", "queue"), ("name", "pause"), ("value", nzo)],
        )?,
        None => crate::yarr::query_get(config, SAB_API, &[("mode", "pause")])?,
    };
    let raw = svc.client_ref().send_get(config, url, None).await?;
    confirm_mutation(&raw, id)?;
    Ok(raw)
}

/// GET `/api?mode=queue&name=resume[&value=NZO]` → resume one job, or resume-all.
pub(super) async fn resume(
    svc: &YarrService,
    config: &ServiceConfig,
    id: Option<&str>,
) -> Result<Value> {
    if let Some(id) = id {
        validate_ids(id)?;
    }
    let url = match id {
        Some(nzo) => crate::yarr::query_get(
            config,
            SAB_API,
            &[("mode", "queue"), ("name", "resume"), ("value", nzo)],
        )?,
        None => crate::yarr::query_get(config, SAB_API, &[("mode", "resume")])?,
    };
    let raw = svc.client_ref().send_get(config, url, None).await?;
    confirm_mutation(&raw, id)?;
    Ok(raw)
}

/// GET `/api?mode=queue&name=delete&value=NZO[&del_files=1]` → remove a job.
///
/// `del_files=1` deletes the downloaded data and is only sent when the caller
/// opts in. A partial deletion is not success, even if SABnzbd returned true.
pub(super) async fn remove(
    svc: &YarrService,
    config: &ServiceConfig,
    id: &str,
    delete_files: bool,
) -> Result<Value> {
    validate_ids(id)?;
    let mut params: Vec<(&str, &str)> = vec![("mode", "queue"), ("name", "delete"), ("value", id)];
    if delete_files {
        params.push(("del_files", "1"));
    }
    let url = crate::yarr::query_get(config, SAB_API, &params)?;
    let raw = svc.client_ref().send_get(config, url, None).await?;
    confirm_mutation(&raw, Some(id))?;
    Ok(raw)
}

fn validate_ids(id: &str) -> Result<std::collections::BTreeSet<&str>> {
    let expected: std::collections::BTreeSet<_> = id.split(',').map(str::trim).collect();
    ensure!(
        expected
            .iter()
            .all(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all")),
        "SABnzbd operations require explicit nzo_ids"
    );
    Ok(expected)
}

fn confirm_mutation(raw: &Value, ids: Option<&str>) -> Result<()> {
    ensure!(
        raw["status"] == true,
        "SABnzbd did not confirm the action; check the queue before retrying"
    );
    if let Some(ids) = ids {
        let expected = validate_ids(ids)?;
        let removed = raw["nzo_ids"]
            .as_array()
            .context("SABnzbd did not confirm all jobs; check the queue before retrying")?;
        let reported: std::collections::BTreeSet<_> =
            removed.iter().filter_map(Value::as_str).collect();
        ensure!(
            reported == expected && reported.len() == removed.len(),
            "SABnzbd confirmed {} of {} requested jobs or returned inconsistent data; check the queue before retrying",
            expected.intersection(&reported).count(),
            expected.len()
        );
    }
    Ok(())
}

#[cfg(test)]
#[path = "sab_tests.rs"]
mod tests;
