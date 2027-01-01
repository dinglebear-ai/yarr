//! Rytdl is an MCP service, not a REST API. Execute only its known, typed
//! operations through an operator-configured executable and fixed `serve` argv.

use std::{path::PathBuf, process::Stdio, time::Duration};

use anyhow::{Result, anyhow, bail};
use rmcp::{
    ServiceExt,
    model::{CallToolRequestParams, CallToolResult},
    transport::TokioChildProcess,
};
use serde_json::{Map, Value, json};
use tokio::sync::Semaphore;
use url::Url;

use crate::{app::YarrService, capability::Capability};

// One process at a time to avoid concurrent mutations of the same deployment's
// local history and archive files. A hung call cannot queue unbounded work.
static YTDL_SLOT: Semaphore = Semaphore::const_new(1);
const START_TIMEOUT: Duration = Duration::from_secs(10);
const READ_TIMEOUT: Duration = Duration::from_secs(25);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_RESULT_BYTES: usize = 1024 * 1024;

/// Strictly local, absolute executable URL; no shell, args, host, or query.
/// The config is administrator-owned. A request cannot select this path.
pub(crate) fn ytdl_executable(base_url: &str) -> Result<PathBuf> {
    let invalid = || {
        anyhow!(
            "YTDL requires an absolute stdio:/// executable URL without credentials, query or fragment"
        )
    };
    if !base_url.starts_with("stdio:///") {
        return Err(invalid());
    }
    let url = Url::parse(base_url).map_err(|_| invalid())?;
    if url.scheme() != "stdio"
        || url.host_str().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid());
    }
    // Convert the opaque stdio scheme using file URL decoding, not a shell.
    let file = Url::parse(&format!("file://{}", url.path())).map_err(|_| invalid())?;
    let path = file.to_file_path().map_err(|_| invalid())?;
    if !path.is_absolute() || path.file_name().is_none() {
        return Err(invalid());
    }
    Ok(path)
}

impl YarrService {
    pub async fn ytdl_status(&self, service: &str) -> Result<Value> {
        // Genuine read from the upstream ledger, limited to zero recent entries.
        self.ytdl_stats(service, Some(0)).await
    }

    pub async fn ytdl_stats(&self, service: &str, limit: Option<i64>) -> Result<Value> {
        let args = json!({"limit": bounded(limit, 0, 100, 10, "limit")?, "response_format":"json"});
        self.ytdl_call(service, "youtube_stats", args, false).await
    }

    pub async fn ytdl_search(
        &self,
        service: &str,
        query: &str,
        limit: Option<i64>,
    ) -> Result<Value> {
        if query.trim().is_empty() || query.len() > 1000 || query.chars().any(char::is_control) {
            bail!("YTDL search query must be 1–1000 bytes without control characters");
        }
        let args = json!({"query":query, "limit": bounded(limit, 1, 25, 10, "limit")?, "response_format":"json"});
        self.ytdl_call(service, "youtube_search", args, false).await
    }

    pub async fn ytdl_probe(&self, service: &str, url: &str) -> Result<Value> {
        validate_url(url)?;
        self.ytdl_call(
            service,
            "youtube_probe",
            json!({"urls":url,"response_format":"json"}),
            false,
        )
        .await
    }

    pub async fn ytdl_download(
        &self,
        service: &str,
        url: &str,
        mode: Option<&str>,
        audio_format: Option<&str>,
        max_height: Option<i64>,
        use_archive: bool,
    ) -> Result<Value> {
        let args = download_args(url, mode, audio_format, max_height, use_archive)?;
        self.ytdl_call(service, "youtube_download", args, true)
            .await
    }

    async fn ytdl_call(
        &self,
        service: &str,
        tool: &'static str,
        args: Value,
        mutates: bool,
    ) -> Result<Value> {
        let config = self.service_of_capability(service, Capability::Ytdl)?;
        let executable = ytdl_executable(&config.base_url)?;
        let args = args
            .as_object()
            .cloned()
            .ok_or_else(|| anyhow!("invalid YTDL arguments"))?;
        let _slot = YTDL_SLOT
            .try_acquire()
            .map_err(|_| anyhow!("YTDL is busy; check existing work before trying again"))?;
        let mut command = tokio::process::Command::new(executable);
        command.arg("serve").env_clear();
        // Inherit only runtime identity, tool resolution, temp directories and
        // the upstream application's own configuration. Never Yarr/auth secrets.
        for (key, value) in std::env::vars_os() {
            let Some(name) = key.to_str() else {
                continue;
            };
            if allowed_env(name) {
                command.env(key, value);
            }
        }
        let (transport, _) = TokioChildProcess::builder(command)
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| anyhow!("could not start configured YTDL service"))?;
        let mut client = tokio::time::timeout(START_TIMEOUT, ().serve(transport))
            .await
            .map_err(|_| anyhow!("YTDL MCP initialization timed out"))?
            .map_err(|_| anyhow!("YTDL MCP initialization failed"))?;
        let timeout = if mutates {
            DOWNLOAD_TIMEOUT
        } else {
            READ_TIMEOUT
        };
        let result = tokio::time::timeout(
            timeout,
            client.call_tool(CallToolRequestParams::new(tool).with_arguments(args)),
        )
        .await;
        let _ = client.close_with_timeout(SHUTDOWN_TIMEOUT).await;
        let failure = || {
            if mutates {
                anyhow!(
                    "YTDL download outcome is unknown; inspect stats and destination before retrying"
                )
            } else {
                anyhow!("YTDL upstream call failed or timed out")
            }
        };
        decode_result(
            result.map_err(|_| failure())?.map_err(|_| failure())?,
            mutates,
        )
    }
}

fn allowed_env(name: &str) -> bool {
    name.starts_with("YTDLP_")
        || matches!(
            name,
            "PATH"
                | "HOME"
                | "USER"
                | "USERPROFILE"
                | "SYSTEMROOT"
                | "SystemRoot"
                | "TEMP"
                | "TMP"
                | "TMPDIR"
                | "XDG_CACHE_HOME"
                | "XDG_CONFIG_HOME"
                | "XDG_DATA_HOME"
        )
}

fn decode_result(result: CallToolResult, mutates: bool) -> Result<Value> {
    if result.is_error == Some(true) {
        if mutates {
            bail!(
                "YTDL reported a download failure; inspect stats and destination before retrying"
            );
        }
        bail!("YTDL reported a tool failure");
    }
    let value = if let Some(value) = result.structured_content {
        value
    } else {
        let mut data = String::new();
        for content in &result.content {
            let text = content
                .as_text()
                .ok_or_else(|| anyhow!("unexpected YTDL result content"))?;
            if data.len().saturating_add(text.text.len()) > MAX_RESULT_BYTES {
                bail!("YTDL response exceeds result size limit");
            }
            data.push_str(&text.text);
        }
        serde_json::from_str(&data).map_err(|_| anyhow!("YTDL did not return valid JSON"))?
    };
    if serde_json::to_vec(&value)?.len() > MAX_RESULT_BYTES {
        bail!("YTDL response exceeds result size limit");
    }
    Ok(value)
}

fn bounded(input: Option<i64>, min: i64, max: i64, default: i64, name: &str) -> Result<i64> {
    let value = input.unwrap_or(default);
    if !(min..=max).contains(&value) {
        bail!("{name} must be between {min} and {max}");
    }
    Ok(value)
}

fn validate_url(value: &str) -> Result<()> {
    let invalid = || {
        anyhow!(
            "YTDL requires a public HTTPS YouTube media URL, without credentials or custom port"
        )
    };
    if !value.starts_with("https://")
        || value.len() > 4096
        || value.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(invalid());
    }
    let parsed = Url::parse(value).map_err(|_| invalid())?;
    if !parsed.username().is_empty() || parsed.password().is_some() || parsed.port().is_some() {
        return Err(invalid());
    }
    let allowed = match parsed.host_str() {
        Some("youtu.be") => {
            let id = parsed.path().trim_start_matches('/');
            !id.is_empty()
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        }
        Some("youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com") => {
            // Do not allow generic paths such as YouTube's external redirect endpoint.
            matches!(parsed.path(), "/watch" | "/playlist")
                || ["/shorts/", "/live/", "/embed/"].iter().any(|prefix| {
                    parsed.path().strip_prefix(prefix).is_some_and(|id| {
                        !id.is_empty()
                            && id
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                    })
                })
        }
        _ => false,
    };
    if !allowed {
        return Err(invalid());
    }
    Ok(())
}

fn download_args(
    url: &str,
    mode: Option<&str>,
    audio_format: Option<&str>,
    max_height: Option<i64>,
    use_archive: bool,
) -> Result<Value> {
    validate_url(url)?;
    let mode = mode.unwrap_or("audio");
    if !matches!(mode, "audio" | "video" | "both") {
        bail!("mode must be audio, video, or both");
    }
    let mut args: Map<String, Value> = Map::from_iter([
        ("urls".into(), json!(url)),
        ("mode".into(), json!(mode)),
        ("response_format".into(), json!("json")),
        ("use_archive".into(), json!(use_archive)),
    ]);
    if let Some(format) = audio_format {
        if !matches!(format, "best" | "mp3" | "m4a" | "opus" | "flac" | "wav") {
            bail!("unsupported audio_format");
        }
        args.insert("audio_format".into(), json!(format));
    }
    if let Some(height) = max_height {
        args.insert(
            "max_height".into(),
            json!(bounded(Some(height), 1, 4320, 1080, "max_height")?),
        );
    }
    Ok(Value::Object(args))
}

#[cfg(test)]
#[path = "ytdl_tests.rs"]
mod tests;
