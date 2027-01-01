//! Audiobookshelf v3.0.1: libraries, item discovery and authenticated user's progress.
use crate::{
    app::YarrService,
    capability::Capability,
    openapi::BodyEncoding,
    yarr::{EncodedRequestBody, OpenApiRequest, helpers::build_operation_url},
};
use anyhow::{Result, bail};
use serde_json::{Value, json};

impl YarrService {
    async fn abs_get(
        &self,
        service: &str,
        path: &str,
        ids: &[(&str, String)],
        query: &[(&str, String)],
    ) -> Result<Value> {
        let config = self.service_of_capability(service, Capability::Audiobookshelf)?;
        let url = build_operation_url(config, path, ids, query)?;
        self.client_ref()
            .send_get(config, url, Some("application/json"))
            .await
    }
    pub async fn abs_libraries(&self, service: &str) -> Result<Value> {
        self.abs_get(service, "/api/libraries", &[], &[]).await
    }
    pub async fn abs_items(
        &self,
        service: &str,
        library_id: &str,
        limit: Option<i64>,
        page: Option<i64>,
    ) -> Result<Value> {
        validate_id(library_id)?;
        let limit = bound(limit, 1, 100, 25, "limit")?;
        let page = bound(page, 0, 100000, 0, "page")?;
        self.abs_get(
            service,
            "/api/libraries/{id}/items",
            &[("id", library_id.into())],
            &[
                ("limit", limit.to_string()),
                ("page", page.to_string()),
                ("minified", "1".into()),
            ],
        )
        .await
    }
    pub async fn abs_search(
        &self,
        service: &str,
        library_id: &str,
        query: &str,
        limit: Option<i64>,
    ) -> Result<Value> {
        validate_id(library_id)?;
        if query.trim().is_empty() || query.len() > 1000 || query.chars().any(char::is_control) {
            bail!("search query must be nonempty, up to 1000 bytes");
        }
        let limit = bound(limit, 1, 100, 12, "limit")?;
        self.abs_get(
            service,
            "/api/libraries/{id}/search",
            &[("id", library_id.into())],
            &[("q", query.into()), ("limit", limit.to_string())],
        )
        .await
    }
    pub async fn abs_item(
        &self,
        service: &str,
        id: &str,
        episode_id: Option<&str>,
    ) -> Result<Value> {
        validate_id(id)?;
        let mut query = vec![("expanded", "1".into()), ("include", "progress".into())];
        if let Some(episode) = episode_id {
            validate_id(episode)?;
            query.push(("episode", episode.into()));
        }
        self.abs_get(service, "/api/items/{id}", &[("id", id.into())], &query)
            .await
    }
    pub async fn abs_in_progress(&self, service: &str, limit: Option<i64>) -> Result<Value> {
        self.abs_get(
            service,
            "/api/me/items-in-progress",
            &[],
            &[("limit", bound(limit, 1, 100, 25, "limit")?.to_string())],
        )
        .await
    }
    pub async fn abs_progress(
        &self,
        service: &str,
        id: &str,
        episode: Option<&str>,
    ) -> Result<Value> {
        let (path, ids) = progress_path(id, episode)?;
        self.abs_get(service, path, &ids, &[]).await
    }
    pub async fn abs_set_progress(
        &self,
        service: &str,
        id: &str,
        episode: Option<&str>,
        position_seconds: i64,
        duration_seconds: i64,
    ) -> Result<Value> {
        let (path, ids) = progress_path(id, episode)?;
        let body = progress_body(position_seconds, duration_seconds)?;
        let config = self.service_of_capability(service, Capability::Audiobookshelf)?;
        let url = build_operation_url(config, path, &ids, &[])?;
        // v3.0.1 returns Express sendStatus(200) (plain "OK"), not JSON.
        let response = self
            .client_ref()
            .request_openapi_url(OpenApiRequest {
                method: reqwest::Method::PATCH,
                service: config,
                url,
                headers: &[],
                body: Some(EncodedRequestBody::Json {
                    media_type: "application/json".into(),
                    value: body,
                }),
                accept: Some("text/plain"),
                expected_encoding: BodyEncoding::Text,
                expected_media_type: "text/plain",
            })
            .await?;
        if response.as_str() != Some("OK") && response != json!({"ok":true,"status":200}) {
            bail!(
                "Audiobookshelf did not confirm playback progress update; inspect progress before retrying"
            );
        }
        Ok(json!({"ok":true,"id":id,"episode_id":episode}))
    }
}
fn validate_id(id: &str) -> Result<()> {
    if id.is_empty()
        || id.len() > 128
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        bail!("invalid Audiobookshelf resource ID");
    }
    Ok(())
}
fn bound(input: Option<i64>, min: i64, max: i64, default: i64, label: &str) -> Result<i64> {
    let n = input.unwrap_or(default);
    if !(min..=max).contains(&n) {
        bail!("{label} must be {min}–{max}");
    }
    Ok(n)
}
fn progress_path(
    id: &str,
    episode: Option<&str>,
) -> Result<(&'static str, Vec<(&'static str, String)>)> {
    validate_id(id)?;
    let mut ids = vec![("id", id.to_owned())];
    let path = if let Some(episode) = episode {
        validate_id(episode)?;
        ids.push(("episode", episode.to_owned()));
        "/api/me/progress/{id}/{episode}"
    } else {
        "/api/me/progress/{id}"
    };
    Ok((path, ids))
}
fn progress_body(position: i64, duration: i64) -> Result<Value> {
    if duration <= 0 || position < 0 || position > duration || duration > 315576000 {
        bail!("duration must be positive and position must be between zero and duration (seconds)");
    }
    // ABS stores its historical progress fraction separately from currentTime.
    let mut body = json!({"duration":duration,"currentTime":position,"progress":position as f64/duration as f64});
    if position == duration {
        body["isFinished"] = json!(true);
    }
    Ok(body)
}
#[cfg(test)]
#[path = "audiobookshelf_tests.rs"]
mod tests;
