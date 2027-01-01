//! Shared downloader (SABnzbd, qBittorrent, MeTube) command descriptors.
//!
//! The per-capability const slice the registry concatenates at its single
//! extension point (`build_curated_commands`). Each
//! [`CommandDescriptor`] is the SSOT for one curated command — its scope, params,
//! allowed kinds (including per-operation adapter support), schema fragment,
//! help line, and handler.
//!
//! ACTION-NAME UNIQUENESS: registry action names are GLOBALLY unique across
//! capabilities, and the ArrManager surface already owns a `queue` command (C1).
//! So these use `download_`-prefixed names (`download_queue`, `download_add`, …);
//! the CLI maps the friendlier kebab verbs (`queue`/`add`/`pause`/`resume`/
//! `remove`) onto them.
//!
//! Handlers are THIN adapters: extract params with the shared parse helpers and
//! call the corresponding `YarrService` method. No business logic here — the
//! per-client path/slim logic lives in `crate::app::download`.

use serde_json::Value;

use crate::actions::model::{READ_SCOPE, WRITE_SCOPE};
use crate::actions::parse::{bool_arg, optional_i64, optional_string, string_arg};
use crate::actions::registry::{
    CommandDescriptor, CommandFuture,
    ParamType::{Boolean, Integer, String as StringParam},
};
use crate::app::YarrService;
use crate::capability::Capability;

/// Shared downloader commands; unsupported verbs are excluded per kind.
pub const DOWNLOAD_COMMANDS: &[CommandDescriptor] = &[
    CommandDescriptor {
        name: "download_queue",
        capability: Capability::DownloadClient,
        description: "List active downloads on the explicit service (SAB slots, qBit torrents, or MeTube queue + pending), slimmed.",
        required_scope: READ_SCOPE,
        required_params: &["service"],
        optional_params: &[],
        destructive: false,
        mutates: false,
        typed_params: &[],
        handler: handle_queue,
    },
    CommandDescriptor {
        name: "download_history",
        capability: Capability::DownloadClient,
        description: "SABnzbd history with completion paths and failure reasons. Optional --start, --limit (default 50, max 500), --failed-only.",
        required_scope: READ_SCOPE,
        required_params: &["service"],
        optional_params: &["start", "limit", "failed_only"],
        destructive: false,
        mutates: false,
        typed_params: &[
            ("start", Integer),
            ("limit", Integer),
            ("failed_only", Boolean),
        ],
        handler: handle_history,
    },
    CommandDescriptor {
        name: "download_add",
        capability: Capability::DownloadClient,
        description: "Queue a new download from a --url/magnet. MeTube takes authorized public HTTPS YouTube URLs only. Non-destructive — \
             runs immediately.",
        required_scope: WRITE_SCOPE,
        required_params: &["service", "url"],
        optional_params: &[],
        destructive: false,
        mutates: true,
        typed_params: &[("url", StringParam)],
        handler: handle_add,
    },
    CommandDescriptor {
        name: "download_pause",
        capability: Capability::DownloadClient,
        description: "Pause SAB/qBit download by --id/--hash, or all when omitted (write). MeTube does not support pause. \
             Non-destructive — runs immediately.",
        required_scope: WRITE_SCOPE,
        required_params: &["service"],
        optional_params: &["id", "hash"],
        destructive: false,
        mutates: true,
        typed_params: &[("id", StringParam), ("hash", StringParam)],
        handler: handle_pause,
    },
    CommandDescriptor {
        name: "download_resume",
        capability: Capability::DownloadClient,
        description: "Resume a download by --id/--hash, or all when omitted (SAB/qBit only). MeTube requires one pending id. \
             Non-destructive — runs immediately.",
        required_scope: WRITE_SCOPE,
        required_params: &["service"],
        optional_params: &["id", "hash"],
        destructive: false,
        mutates: true,
        typed_params: &[("id", StringParam), ("hash", StringParam)],
        handler: handle_resume,
    },
    CommandDescriptor {
        name: "download_remove",
        capability: Capability::DownloadClient,
        description: "Remove a download by --id/--hash; SAB/qBit --delete-files also deletes data. MeTube cancels only active/pending items, never clears completed history. \
             File deletion defaults off. DESTRUCTIVE — by default on MCP the connected client is elicited for \
             confirmation before this runs.",
        required_scope: WRITE_SCOPE,
        required_params: &["service"],
        optional_params: &["id", "hash", "delete_files"],
        destructive: true,
        mutates: true,
        typed_params: &[
            ("id", StringParam),
            ("hash", StringParam),
            ("delete_files", Boolean),
        ],
        handler: handle_remove,
    },
];

// ── thin handler adapters (marshal params → service method) ──────────────────────

fn handle_queue<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        let service = string_arg(args, "service")?;
        svc.download_queue(&service).await
    })
}

fn handle_history<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        svc.download_history(
            &string_arg(args, "service")?,
            optional_i64(args, "start")?.unwrap_or(0),
            optional_i64(args, "limit")?.unwrap_or(50),
            bool_arg(args, "failed_only")?,
        )
        .await
    })
}

fn handle_add<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        let service = string_arg(args, "service")?;
        let url = string_arg(args, "url")?;
        svc.download_add(&service, &url).await
    })
}

fn handle_pause<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        let service = string_arg(args, "service")?;
        let id = download_id(args)?;
        svc.download_pause(&service, id.as_deref()).await
    })
}

fn handle_resume<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        let service = string_arg(args, "service")?;
        let id = download_id(args)?;
        svc.download_resume(&service, id.as_deref()).await
    })
}

fn handle_remove<'a>(svc: &'a YarrService, args: &'a Value) -> CommandFuture<'a> {
    Box::pin(async move {
        let service = string_arg(args, "service")?;
        let id = download_id(args)?.ok_or_else(|| {
            crate::actions::model::ValidationError::MissingField { field: "id".into() }
        })?;
        svc.download_remove(&service, &id, bool_arg(args, "delete_files")?)
            .await
    })
}

/// The download identifier: SABnzbd uses `nzo_id`, qBittorrent uses `hash`. Both
/// are exposed via `--id` (canonical) and `--hash` (qbit-friendly alias); either
/// param resolves to the same value here.
fn download_id(args: &Value) -> anyhow::Result<Option<String>> {
    // A supplied blank/null selector must not silently become an all-job
    // pause/resume. Only omission of both keys means "all".
    let read = |key| -> anyhow::Result<Option<String>> {
        if args.get(key).is_none() {
            return Ok(None);
        }
        optional_string(args, key)?
            .map(Some)
            .ok_or_else(|| anyhow::anyhow!("{key} must be non-empty when supplied"))
    };
    let id = read("id")?;
    let hash = read("hash")?;
    if id.as_ref().zip(hash.as_ref()).is_some_and(|(a, b)| a != b) {
        anyhow::bail!("id and hash refer to different targets");
    }
    Ok(id.or(hash))
}

#[cfg(test)]
#[path = "download_tests.rs"]
mod tests;
