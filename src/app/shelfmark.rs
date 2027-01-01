//! Shelfmark 1.9.2 API: dashboard, metadata and download queue.

use anyhow::{Result, bail};
use serde_json::{Value, json};

use crate::app::YarrService;
use crate::capability::Capability;
use crate::yarr::helpers::build_operation_url;

/// A metadata-backed book-level request, not a caller supplied release URL.
pub struct BookRequest<'a> {
    pub title: &'a str,
    pub author: &'a str,
    pub provider: &'a str,
    pub provider_id: &'a str,
    pub content_type: &'a str,
    pub source: Option<&'a str>,
    pub note: Option<&'a str>,
}
impl YarrService {
    async fn shelfmark_get(
        &self,
        service: &str,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<Value> {
        let config = self.service_of_capability(service, Capability::Shelfmark)?;
        let url = build_operation_url(config, path, &[], query)?;
        self.client_ref()
            .send_get(config, url, Some("application/json"))
            .await
    }

    pub async fn shelfmark_stats(&self, service: &str) -> Result<Value> {
        self.shelfmark_get(service, "/api/stats", &[]).await
    }

    pub async fn shelfmark_queue(&self, service: &str) -> Result<Value> {
        self.shelfmark_get(service, "/api/status", &[]).await
    }

    pub async fn shelfmark_active(&self, service: &str) -> Result<Value> {
        self.shelfmark_get(service, "/api/downloads/active", &[])
            .await
    }

    pub async fn shelfmark_providers(&self, service: &str) -> Result<Value> {
        self.shelfmark_get(service, "/api/metadata/providers", &[])
            .await
    }

    pub async fn shelfmark_search(
        &self,
        service: &str,
        query: &str,
        provider: Option<&str>,
        content_type: Option<&str>,
        limit: Option<i64>,
        page: Option<i64>,
    ) -> Result<Value> {
        if query.trim().is_empty() {
            bail!("query must not be empty");
        }
        if let Some(content_type) = content_type
            && !matches!(content_type, "ebook" | "audiobook" | "combined")
        {
            bail!("content_type must be ebook, audiobook or combined");
        }
        if limit.is_some_and(|n| !(1..=100).contains(&n)) {
            bail!("limit must be 1 through 100");
        }
        if page.is_some_and(|n| n < 1) {
            bail!("page must be positive");
        }
        let mut params = vec![("query", query.to_owned())];
        if let Some(v) = provider {
            params.push(("provider", v.to_owned()));
        }
        if let Some(v) = content_type {
            params.push(("content_type", v.to_owned()));
        }
        if let Some(v) = limit {
            params.push(("limit", v.to_string()));
        }
        if let Some(v) = page {
            params.push(("page", v.to_string()));
        }
        self.shelfmark_get(service, "/api/metadata/search", &params)
            .await
    }

    pub async fn shelfmark_requests(
        &self,
        service: &str,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Value> {
        if limit.is_some_and(|n| !(1..=100).contains(&n)) {
            bail!("limit must be 1 through 100");
        }
        if offset.is_some_and(|n| n < 0) {
            bail!("offset must not be negative");
        }
        let query = [
            ("limit", limit.unwrap_or(40).to_string()),
            ("offset", offset.unwrap_or(0).to_string()),
        ];
        self.shelfmark_get(service, "/api/requests", &query).await
    }

    pub async fn shelfmark_add_request(
        &self,
        service: &str,
        request: BookRequest<'_>,
    ) -> Result<Value> {
        if !matches!(request.content_type, "ebook" | "audiobook") {
            bail!("content_type must be ebook or audiobook");
        }
        for value in [
            request.title,
            request.author,
            request.provider,
            request.provider_id,
        ] {
            if value.trim().is_empty() || value.len() > 1000 {
                bail!("book metadata fields must be non-empty and at most 1000 bytes");
            }
        }
        if request.note.is_some_and(|note| note.len() > 1000) {
            bail!("note must be at most 1000 bytes");
        }
        let config = self.service_of_capability(service, Capability::Shelfmark)?;
        let url = build_operation_url(config, "/api/requests", &[], &[])?;
        let body = json!({
            "book_data": {"title": request.title, "author": request.author, "provider": request.provider, "provider_id": request.provider_id, "content_type": request.content_type},
            "context": {"source": request.source.unwrap_or("*"), "content_type": request.content_type, "request_level": "book"},
            "note": request.note,
        });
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

    pub async fn shelfmark_cancel(&self, service: &str, id: &str) -> Result<Value> {
        if id.trim().is_empty() || id.contains(['/', '\\', '%']) || matches!(id, "." | "..") {
            bail!("invalid queue task id");
        }
        let config = self.service_of_capability(service, Capability::Shelfmark)?;
        let url = build_operation_url(
            config,
            "/api/download/{id}/cancel",
            &[("id", id.into())],
            &[],
        )?;
        self.client_ref()
            .request_url(
                reqwest::Method::DELETE,
                config,
                url,
                None,
                Some("application/json"),
            )
            .await
    }
}
#[cfg(test)]
#[path = "shelfmark_tests.rs"]
mod tests;
