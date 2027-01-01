//! Tracearr public API capability.

use crate::actions::parse::string_arg;
use crate::actions::registry::ParamType;
use anyhow::{Result, ensure};
use serde_json::{Value, json};

use crate::app::YarrService;
use crate::capability::Capability;
use crate::config::ServiceConfig;
use crate::yarr::helpers::build_operation_url;

impl YarrService {
    fn trace_context<'a>(&'a self, service: &str) -> Result<&'a ServiceConfig> {
        self.service_of_capability(service, Capability::Trace)
    }

    pub async fn trace_health(&self, service: &str) -> Result<Value> {
        self.trace_get(service, "/api/v1/public/health", Vec::new())
            .await
    }

    pub async fn trace_stats(&self, service: &str) -> Result<Value> {
        self.trace_get(service, "/api/v1/public/stats", Vec::new())
            .await
    }

    pub async fn trace_today(&self, service: &str, timezone: Option<&str>) -> Result<Value> {
        let query = optional_query("timezone", timezone);
        self.trace_get(service, "/api/v1/public/stats/today", query)
            .await
    }

    pub async fn trace_activity(&self, service: &str, period: Option<&str>) -> Result<Value> {
        let query = optional_query("period", period);
        self.trace_get(service, "/api/v1/public/activity", query)
            .await
    }

    pub async fn trace_streams(&self, service: &str, summary: bool) -> Result<Value> {
        let query = if summary {
            vec![("summary", "true".to_string())]
        } else {
            Vec::new()
        };
        self.trace_get(service, "/api/v1/public/streams", query)
            .await
    }

    pub async fn trace_users(
        &self,
        service: &str,
        page: Option<i64>,
        page_size: Option<i64>,
    ) -> Result<Value> {
        self.trace_get(
            service,
            "/api/v1/public/users",
            paging_query(page, page_size),
        )
        .await
    }

    pub async fn trace_violations(
        &self,
        service: &str,
        page: Option<i64>,
        page_size: Option<i64>,
    ) -> Result<Value> {
        self.trace_get(
            service,
            "/api/v1/public/violations",
            paging_query(page, page_size),
        )
        .await
    }

    pub async fn trace_history(
        &self,
        service: &str,
        page: Option<i64>,
        page_size: Option<i64>,
    ) -> Result<Value> {
        self.trace_get(
            service,
            "/api/v1/public/history",
            paging_query(page, page_size),
        )
        .await
    }

    /// DESTRUCTIVE — by default on MCP the connected client is elicited for confirmation
    /// before dispatch reaches here.
    pub async fn trace_terminate_stream(
        &self,
        service: &str,
        id: &str,
        reason: Option<&str>,
    ) -> Result<Value> {
        let config = self.trace_context(service)?;
        let url = build_operation_url(
            config,
            "/api/v1/public/streams/{id}/terminate",
            &[("id", id.to_string())],
            &[],
        )?;
        let body = match reason {
            Some(reason) => json!({ "reason": reason }),
            None => Value::Object(serde_json::Map::new()),
        };
        self.client_ref()
            .request_url(
                reqwest::Method::POST,
                config,
                url,
                Some(body),
                Some("application/json"),
            )
            .await
    }

    async fn trace_get(
        &self,
        service: &str,
        path: &str,
        query: Vec<(&str, String)>,
    ) -> Result<Value> {
        let config = self.trace_context(service)?;
        let url = build_operation_url(config, path, &[], &query)?;
        self.client_ref()
            .send_get(config, url, Some("application/json"))
            .await
    }
}

fn optional_query(name: &'static str, value: Option<&str>) -> Vec<(&'static str, String)> {
    value
        .filter(|v| !v.trim().is_empty())
        .map(|v| vec![(name, v.to_string())])
        .unwrap_or_default()
}

fn paging_query(page: Option<i64>, page_size: Option<i64>) -> Vec<(&'static str, String)> {
    let mut query = Vec::new();
    if let Some(page) = page {
        query.push(("page", page.to_string()));
    }
    if let Some(page_size) = page_size {
        query.push(("pageSize", page_size.to_string()));
    }
    query
}

impl YarrService {
    pub(crate) async fn trace_v2(
        &self,
        args: &Value,
        path: &'static str,
        fields: &[(&str, ParamType)],
    ) -> Result<Value> {
        let config = self.trace_context(&string_arg(args, "service")?)?;
        let url = trace_v2_url(config, args, path, fields)?;
        self.client_ref()
            .send_get(config, url, Some("application/json"))
            .await
    }
}

// Keep the opaque cursor and the upstream envelope (including meta.nextCursor)
// intact. Never downgrade to v1: its page numbers and user IDs mean different things.
fn trace_v2_url(
    config: &ServiceConfig,
    args: &Value,
    path: &str,
    fields: &[(&str, ParamType)],
) -> Result<reqwest::Url> {
    let mut path_args = Vec::new();
    let mut query = Vec::new();
    let params = args
        .as_object()
        .ok_or_else(|| anyhow::anyhow!("expected Tracearr parameters"))?;
    for (key, value) in params {
        if matches!(key.as_str(), "service" | "action") {
            continue;
        }
        let &(_, ty) = fields
            .iter()
            .find(|(field, _)| *field == key)
            .ok_or_else(|| anyhow::anyhow!("unsupported Tracearr filter: {key}"))?;
        let raw = match ty {
            ParamType::String => {
                let text = value
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| anyhow::anyhow!("expected non-empty string for {key}"))?;
                validate_trace_string(path, key, text)?;
                text.to_owned()
            }
            ParamType::Integer => {
                let n = value
                    .as_i64()
                    .ok_or_else(|| anyhow::anyhow!("expected integer for {key}"))?;
                let max = match key.as_str() {
                    "days" => 365,
                    "page_size"
                        if path.ends_with("/top-media") || path.ends_with("/watched-media") =>
                    {
                        1000
                    }
                    "page_size" => 100,
                    _ => i64::MAX,
                };
                ensure!((1..=max).contains(&n), "{key} must be in 1..={max}");
                n.to_string()
            }
            ParamType::Boolean => value
                .as_bool()
                .ok_or_else(|| anyhow::anyhow!("expected boolean for {key}"))?
                .to_string(),
            _ => anyhow::bail!("unexpected Tracearr parameter type"),
        };
        match key.as_str() {
            "id" | "ref" => path_args.push((key.as_str(), raw)),
            "page_size" => query.push(("pageSize", raw)),
            field => query.push((field, raw)),
        }
    }
    if path.ends_with("/top-media") || path.ends_with("/watched-media") {
        ensure!(params.contains_key("media_type"), "media_type is required");
    }
    build_operation_url(config, path, &path_args, &query)
}

fn validate_trace_string(path: &str, key: &str, text: &str) -> Result<()> {
    let valid = match key {
        "id" | "user_id" | "server_id" | "server_user_id" | "media_id" | "rule_id" => {
            trace_uuid(text)
        }
        "ref" => {
            trace_uuid(text)
                || matches!(text.split(':').collect::<Vec<_>>().as_slice(),
            ["movie" | "episode" | "show","imdb" | "tmdb" | "tvdb",id] if !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()))
        }
        "severity" => matches!(text, "low" | "warning" | "high"),
        "sort" => matches!(text, "plays" | "watch_time" | "viewers"),
        "min_state" => matches!(text, "watched" | "partial"),
        "window" => matches!(text, "all_time" | "last_7" | "last_30"),
        "media_type" if path.ends_with("/top-media") => matches!(text, "movie" | "show"),
        "media_type" if path.ends_with("/watched-media") => {
            matches!(text, "movie" | "show" | "episode")
        }
        "media_type" if path.ends_with("/recently-added") => matches!(
            text,
            "movie" | "episode" | "season" | "show" | "artist" | "album" | "track" | "photo"
        ),
        "media_type" => matches!(
            text,
            "movie" | "episode" | "track" | "live" | "photo" | "trailer" | "unknown"
        ),
        "imdb_id" => text.len() <= 20,
        "rating_key" => text.len() <= 255,
        "library_id" => text.len() <= 100,
        _ => true,
    };
    ensure!(valid, "invalid Tracearr {key}");
    Ok(())
}

fn trace_uuid(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

#[cfg(test)]
#[path = "trace_tests.rs"]
mod tests;
