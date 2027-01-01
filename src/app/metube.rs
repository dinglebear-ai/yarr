//! MeTube HTTP API adapter. Only curated routes; no arbitrary upstream options.
use crate::{app::YarrService, capability::Capability, yarr::helpers::build_operation_url};
use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};
use url::Url;

impl YarrService {
    async fn metube_get(&self, service: &str, path: &str) -> Result<Value> {
        let config = self.service_of_capability(service, Capability::Metube)?;
        let url = build_operation_url(config, path, &[], &[])?;
        self.client_ref()
            .send_get(config, url, Some("application/json"))
            .await
    }
    async fn metube_post(&self, service: &str, path: &str, body: Value) -> Result<Value> {
        let config = self.service_of_capability(service, Capability::Metube)?;
        let url = build_operation_url(config, path, &[], &[])?;
        let result = self
            .client_ref()
            .request_url(
                reqwest::Method::POST,
                config,
                url,
                Some(body),
                Some("application/json"),
            )
            .await?;
        // Upstream uses application-level error status even on HTTP 200.
        if result.get("status").and_then(Value::as_str) != Some("ok") {
            bail!("MeTube did not confirm the action; inspect history before retrying");
        }
        Ok(result)
    }
    pub async fn metube_history(&self, service: &str) -> Result<Value> {
        self.metube_get(service, "/history").await
    }
    pub async fn metube_formats(&self, service: &str) -> Result<Value> {
        self.metube_get(service, "/formats").await
    }
    pub async fn metube_presets(&self, service: &str) -> Result<Value> {
        self.metube_get(service, "/presets").await
    }
    pub async fn metube_subscriptions(&self, service: &str) -> Result<Value> {
        self.metube_get(service, "/subscriptions").await
    }
    pub async fn metube_add(
        &self,
        service: &str,
        url: &str,
        download_type: Option<&str>,
        format: Option<&str>,
        quality: Option<&str>,
        pending: bool,
    ) -> Result<Value> {
        self.metube_post(
            service,
            "/add",
            add_body(url, download_type, format, quality, pending)?,
        )
        .await
    }
    pub async fn metube_start(&self, service: &str, id: &str) -> Result<Value> {
        validate_id(id)?;
        self.metube_post(service, "/start", json!({"ids":[id]}))
            .await
    }
    pub async fn metube_cancel(&self, service: &str, id: &str) -> Result<Value> {
        validate_id(id)?;
        self.metube_post(
            service,
            "/delete",
            json!({"ids":[id],"where":"queue","delete_files":false}),
        )
        .await
    }
    /// Explicit native operation: upstream may delete files despite delete_files=false
    /// when DELETE_FILE_ON_TRASHCAN=true. Never used by portable download_remove.
    pub async fn metube_clear(&self, service: &str, id: &str) -> Result<Value> {
        validate_id(id)?;
        self.metube_post(
            service,
            "/delete",
            json!({"ids":[id],"where":"done","delete_files":false}),
        )
        .await
    }
}

fn validate_id(id: &str) -> Result<()> {
    if id.is_empty() || id.len() > 1024 || id.chars().any(char::is_control) {
        bail!("invalid MeTube item ID");
    }
    Ok(())
}

fn validate_url(value: &str) -> Result<()> {
    let invalid = || {
        anyhow!(
            "MeTube requires a public HTTPS YouTube media URL, without credentials or custom port"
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

fn add_body(
    url: &str,
    download_type: Option<&str>,
    format: Option<&str>,
    quality: Option<&str>,
    pending: bool,
) -> Result<Value> {
    validate_url(url)?;
    let download_type = download_type.unwrap_or("video");
    let format = format.unwrap_or(match download_type {
        "audio" => "m4a",
        "captions" => "srt",
        "thumbnail" => "jpg",
        _ => "any",
    });
    let quality = quality.unwrap_or("best");
    let valid = match download_type {
        "video" => {
            matches!(format, "any" | "mp4" | "ios")
                && matches!(
                    quality,
                    "best" | "worst" | "2160" | "1440" | "1080" | "720" | "480" | "360" | "240"
                )
        }
        "audio" => {
            matches!(format, "auto" | "m4a" | "mp3" | "opus" | "wav" | "flac")
                && (quality == "best"
                    || (matches!(format, "mp3" | "m4a") && matches!(quality, "192" | "128"))
                    || (format == "mp3" && quality == "320"))
        }
        "captions" => {
            matches!(
                format,
                "srt" | "txt" | "vtt" | "ttml" | "sbv" | "scc" | "dfxp"
            ) && quality == "best"
        }
        "thumbnail" => format == "jpg" && quality == "best",
        _ => false,
    };
    if !valid {
        bail!("unsupported MeTube download type, format or quality; inspect metube_formats");
    }
    Ok(
        json!({"url":url,"download_type":download_type,"codec":"auto","format":format,"quality":quality,"auto_start":!pending,"playlist_item_limit":1}),
    )
}

#[cfg(test)]
#[path = "metube_tests.rs"]
mod tests;
