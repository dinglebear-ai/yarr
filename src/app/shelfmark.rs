//! Shelfmark 1.9.2 API: dashboard, metadata and download queue.

use crate::actions::parse::{optional_i64, optional_string, string_arg};
use anyhow::{Result, anyhow, bail};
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
        let mut result = self
            .client_ref()
            .send_get(config, url, Some("application/json"))
            .await?;
        scrub_sensitive(&mut result);
        Ok(result)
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
        status: Option<&str>,
    ) -> Result<Value> {
        if limit.is_some_and(|n| !(1..=100).contains(&n)) {
            bail!("limit must be 1 through 100");
        }
        if offset.is_some_and(|n| n < 0) {
            bail!("offset must not be negative");
        }
        let mut query = vec![
            ("limit", limit.unwrap_or(40).to_string()),
            ("offset", offset.unwrap_or(0).to_string()),
        ];
        if let Some(status) = status {
            slug(status, "status")?;
            query.push(("status", status.into()));
        }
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
        slug(request.provider, "provider")?;
        valid_id(request.provider_id, "provider_id")?;
        if let Some(source) = request.source
            && source != "*"
        {
            slug(source, "source")?;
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
        let mut result = self
            .client_ref()
            .request_url(
                reqwest::Method::POST,
                config,
                url,
                Some(body),
                Some("application/json"),
            )
            .await?;
        scrub_sensitive(&mut result);
        Ok(result)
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
/// Fixed, reviewed endpoint choices; never accept a caller-built HTTP path.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ShelfmarkOperation {
    Health,
    Config,
    MetadataConfig,
    FieldOptions,
    Book,
    BookTargets,
    BookTargetsBatch,
    BookTargetSet,
    QueueOrder,
    Retry,
    Priority,
    Reorder,
    Activity,
    History,
    Dismiss,
    DismissMany,
    ClearHistory,
    RequestPolicy,
    CancelRequest,
    RequestCounts,
    ReleaseSources,
    Releases,
    SourceRecord,
    ReleaseInspect,
    DownloadRelease,
    CrossFormat,
    CrossFormatTagsPreview,
    CrossFormatTagsApply,
    SeriesGaps,
    BatchRequests,
    AdminRequests,
    ApproveRequest,
    RejectRequest,
    ReopenRequest,
    SeriesGapRequests,
}

impl YarrService {
    pub(crate) async fn shelfmark_operation(
        &self,
        service: &str,
        op: ShelfmarkOperation,
        args: &Value,
    ) -> Result<Value> {
        use ShelfmarkOperation::*;
        use reqwest::Method;
        let config = self.service_of_capability(service, Capability::Shelfmark)?;
        let mut path_args = Vec::new();
        let mut query = Vec::new();
        let mut body = None;
        let (method, path) = match op {
            Health => (Method::GET, "/api/health"),
            Config => (Method::GET, "/api/config"),
            MetadataConfig | FieldOptions => {
                if let Some(provider) = optional_string(args, "provider")? {
                    slug(&provider, "provider")?;
                    query.push(("provider", provider));
                }
                if let Some(ct) = optional_string(args, "content_type")? {
                    content_type(&ct, true)?;
                    query.push(("content_type", ct));
                }
                if matches!(op, FieldOptions) {
                    query.push(("field", field(args, "field")?));
                    optional_query(args, &["query"], &mut query)?;
                    (Method::GET, "/api/metadata/field-options")
                } else {
                    (Method::GET, "/api/metadata/config")
                }
            }
            Book | BookTargets | BookTargetSet | BookTargetsBatch => {
                path_args.push(("provider", slug_field(args, "provider")?));
                if matches!(op, BookTargetsBatch) {
                    body = Some(json!({"book_ids": ids(args, "book_ids")?}));
                    (Method::POST, "/api/metadata/book/{provider}/targets/batch")
                } else {
                    path_args.push(("book_id", identifier(args, "book_id")?));
                    match op {
                        Book => (Method::GET, "/api/metadata/book/{provider}/{book_id}"),
                        BookTargets => (
                            Method::GET,
                            "/api/metadata/book/{provider}/{book_id}/targets",
                        ),
                        _ => {
                            body = Some(
                                json!({"target": field(args, "target")?, "selected": boolean(args,"selected")?}),
                            );
                            (
                                Method::PUT,
                                "/api/metadata/book/{provider}/{book_id}/targets",
                            )
                        }
                    }
                }
            }
            QueueOrder => (Method::GET, "/api/queue/order"),
            Retry | Priority => {
                path_args.push(("id", identifier(args, "id")?));
                if matches!(op, Priority) {
                    body = Some(json!({"priority": priority(args)?}));
                    (Method::PUT, "/api/queue/{id}/priority")
                } else {
                    (Method::POST, "/api/download/{id}/retry")
                }
            }
            Reorder => {
                let ids = ids(args, "task_ids")?;
                let values = args
                    .get("priorities")
                    .and_then(Value::as_array)
                    .ok_or_else(|| anyhow!("priorities must be an integer array"))?;
                if ids.len() != values.len() {
                    bail!("task_ids and priorities must have equal lengths");
                }
                let mut mapping = serde_json::Map::new();
                for (id, val) in ids.into_iter().zip(values) {
                    let n = val
                        .as_i64()
                        .ok_or_else(|| anyhow!("priority must be an integer"))?;
                    validate_priority(n)?;
                    if mapping.insert(id, json!(n)).is_some() {
                        bail!("duplicate queue task ID");
                    }
                }
                body = Some(json!({"book_priorities": mapping}));
                (Method::POST, "/api/queue/reorder")
            }
            Activity => (Method::GET, "/api/activity/snapshot"),
            History => {
                query = page_query(args)?;
                (Method::GET, "/api/activity/history")
            }
            Dismiss => {
                body = Some(dismiss_item(&field(args, "item_key")?)?);
                (Method::POST, "/api/activity/dismiss")
            }
            DismissMany => {
                let values = strings(args, "item_keys")?;
                let items = values
                    .iter()
                    .map(|s| dismiss_item(s))
                    .collect::<Result<Vec<_>>>()?;
                body = Some(json!({"items": items}));
                (Method::POST, "/api/activity/dismiss-many")
            }
            ClearHistory => (Method::DELETE, "/api/activity/history"),
            RequestPolicy => (Method::GET, "/api/request-policy"),
            CancelRequest => {
                let id = integer(args, "request_id")?;
                if id <= 0 {
                    bail!("request_id must be positive");
                }
                path_args.push(("request_id", id.to_string()));
                (Method::DELETE, "/api/requests/{request_id}")
            }
            RequestCounts => (Method::GET, "/api/admin/requests/count"),
            ReleaseSources => (Method::GET, "/api/release-sources"),
            Releases => {
                query.push(("provider", slug_field(args, "provider")?));
                query.push(("book_id", identifier(args, "book_id")?));
                if let Some(source) = optional_string(args, "source")? {
                    slug(&source, "source")?;
                    query.push(("source", source));
                }
                optional_query(
                    args,
                    &["title", "author", "languages", "indexers"],
                    &mut query,
                )?;
                if let Some(ct) = optional_string(args, "content_type")? {
                    content_type(&ct, false)?;
                    query.push(("content_type", ct));
                }
                if args.get("expand_search").is_some() {
                    query.push(("expand_search", boolean(args, "expand_search")?.to_string()));
                }
                (Method::GET, "/api/releases")
            }
            SourceRecord => {
                path_args.push(("source", slug_field(args, "source")?));
                path_args.push(("record_id", identifier(args, "record_id")?));
                (
                    Method::GET,
                    "/api/release-sources/{source}/records/{record_id}",
                )
            }
            ReleaseInspect | DownloadRelease => {
                let mut item = json!({"source": slug_field(args,"source")?, "source_id": identifier(args,"source_id")?});
                for key in ["title", "author"] {
                    if let Some(value) = optional_string(args, key)? {
                        check_field(&value, key)?;
                        item[key] = json!(value);
                    }
                }
                if let Some(ct) = optional_string(args, "content_type")? {
                    content_type(&ct, false)?;
                    item["content_type"] = json!(ct);
                }
                if matches!(op, DownloadRelease) {
                    if let Some(format) = optional_string(args, "format")? {
                        slug(&format, "format")?;
                        item["format"] = json!(format);
                    }
                    item["title"] = json!(field(args, "title")?);
                    let ct = field(args, "content_type")?;
                    content_type(&ct, false)?;
                    item["content_type"] = json!(ct);
                    if args.get("priority").is_some() {
                        item["priority"] = json!(priority(args)?);
                    }
                    body = Some(item);
                    (Method::POST, "/api/releases/download")
                } else {
                    body = Some(item);
                    (Method::POST, "/api/releases/inspect")
                }
            }
            CrossFormat => (Method::GET, "/api/admin/library/cross-format"),
            CrossFormatTagsPreview | CrossFormatTagsApply => {
                body = Some(json!({"dry_run": matches!(op,CrossFormatTagsPreview)}));
                (
                    Method::POST,
                    "/api/admin/library/cross-format/audiobookshelf-tags",
                )
            }
            SeriesGaps => (Method::GET, "/api/admin/series-gaps"),
            AdminRequests => {
                query = page_query(args)?;
                if let Some(status) = optional_string(args, "status")? {
                    slug(&status, "status")?;
                    query.push(("status", status));
                }
                (Method::GET, "/api/admin/requests")
            }
            ApproveRequest | RejectRequest | ReopenRequest => {
                let id = integer(args, "request_id")?;
                if id <= 0 {
                    bail!("request_id must be positive");
                }
                path_args.push(("request_id", id.to_string()));
                let payload = if matches!(op, ApproveRequest) {
                    json!({"manual_approval": true})
                } else {
                    json!({})
                };
                body = Some(payload);
                let path = match op {
                    ApproveRequest => "/api/admin/requests/{request_id}/fulfil",
                    RejectRequest => "/api/admin/requests/{request_id}/reject",
                    _ => "/api/admin/requests/{request_id}/reopen",
                };
                (Method::POST, path)
            }
            BatchRequests => {
                let provider = slug_field(args, "provider")?;
                let ct = field(args, "content_type")?;
                content_type(&ct, false)?;
                let ids = ids(args, "provider_ids")?;
                let titles = repeated_text(args, "titles")?;
                let authors = repeated_text(args, "authors")?;
                if ids.len() != titles.len() || ids.len() != authors.len() {
                    bail!("provider_ids, titles, and authors must have equal lengths");
                }
                body = Some(json!({"requests": ids.into_iter().zip(titles).zip(authors)
                    .map(|((id,title),author)| json!({
                        "book_data":{"title":title,"author":author,"provider":provider,"provider_id":id,"content_type":ct},
                        "context":{"source":"*","content_type":ct,"request_level":"book"}
                    })).collect::<Vec<_>>()}));
                (Method::POST, "/api/requests/batch")
            }
            SeriesGapRequests => {
                let series_id = integer(args, "series_id")?;
                if series_id <= 0 {
                    bail!("series_id must be positive");
                }
                let ct = field(args, "content_type")?;
                content_type(&ct, false)?;
                body = Some(
                    json!({"items": ids(args,"provider_ids")?.into_iter().map(|id|
                    json!({"series_id":series_id,"provider_id":id,"content_type":ct})).collect::<Vec<_>>()}),
                );
                (Method::POST, "/api/admin/series-gaps/requests")
            }
        };
        let url = build_operation_url(config, path, &path_args, &query)?;
        let mut result = self
            .client_ref()
            .request_url(method, config, url, body, Some("application/json"))
            .await?;
        scrub_sensitive(&mut result);
        if matches!(
            op,
            AdminRequests | ApproveRequest | RejectRequest | ReopenRequest | BatchRequests
        ) {
            result = project_request_rows(result);
        }
        if matches!(op, SeriesGapRequests) {
            scrub_request_identity(&mut result);
        }
        Ok(result)
    }
}

fn repeated_text(args: &Value, name: &str) -> Result<Vec<String>> {
    let rows = args
        .get(name)
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("{name} must be a string array"))?;
    if !(1..=50).contains(&rows.len()) {
        bail!("{name} must contain 1–50 entries");
    }
    rows.iter()
        .map(|row| {
            let text = row
                .as_str()
                .ok_or_else(|| anyhow!("{name} must contain strings"))?;
            check_field(text, name)?;
            Ok(text.to_owned())
        })
        .collect()
}

/// Allowlist only request and book metadata, never requester/reviewer identities.
fn project_request_rows(value: Value) -> Value {
    match value {
        Value::Array(rows) => Value::Array(rows.into_iter().map(project_request_rows).collect()),
        Value::Object(mut row) => {
            let queued = row.get("kind").and_then(Value::as_str) == Some("download");
            row.retain(|key, value| {
                if queued {
                    return match key.as_str() {
                        "source" | "source_id" => {
                            value.as_str().is_some_and(|id| valid_id(id, key).is_ok())
                        }
                        "priority" => value.is_number(),
                        "kind" | "status" | "title" | "content_type" => value.is_string(),
                        _ => false,
                    };
                }
                matches!(
                    key.as_str(),
                    "id" | "status" | "created_at" | "updated_at" | "book_data" | "task_id"
                ) && (key == "book_data" || value.is_string() || value.is_number())
            });
            if let Some(book) = row.get_mut("book_data") {
                if let Some(fields) = book.as_object_mut() {
                    fields.retain(|key, val| {
                        matches!(
                            key.as_str(),
                            "title" | "author" | "provider" | "provider_id" | "content_type"
                        ) && val.is_string()
                    });
                } else {
                    *book = Value::Null;
                }
            }
            Value::Object(row)
        }
        _ => Value::Null,
    }
}

fn scrub_request_identity(value: &mut Value) {
    match value {
        Value::Object(row) => {
            row.retain(|k, _| {
                ![
                    "user",
                    "reviewer",
                    "requester",
                    "username",
                    "email",
                    "admin_note",
                    "note",
                    "release_data",
                ]
                .iter()
                .any(|part| k.to_ascii_lowercase().contains(part))
            });
            for v in row.values_mut() {
                scrub_request_identity(v);
            }
        }
        Value::Array(rows) => rows.iter_mut().for_each(scrub_request_identity),
        _ => {}
    }
}

fn check_field(v: &str, name: &str) -> Result<()> {
    if v.trim().is_empty() || v.len() > 1000 || v.chars().any(char::is_control) {
        bail!("{name} must be non-empty, at most 1000 bytes and free of control characters");
    }
    Ok(())
}
fn field(args: &Value, name: &str) -> Result<String> {
    let v = string_arg(args, name)?;
    check_field(&v, name)?;
    Ok(v)
}
fn slug(v: &str, name: &str) -> Result<()> {
    if v.is_empty()
        || v.len() > 100
        || !v
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
    {
        bail!("{name} must be a provider/source identifier");
    }
    Ok(())
}
fn slug_field(args: &Value, name: &str) -> Result<String> {
    let v = field(args, name)?;
    slug(&v, name)?;
    Ok(v)
}
fn valid_id(v: &str, name: &str) -> Result<()> {
    check_field(v, name)?;
    // Opaque identifiers only; never forward caller-supplied URI/path syntax.
    if matches!(v, "." | "..")
        || !v
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
    {
        bail!("{name} must be an opaque ID (not a URL or filesystem path)");
    }
    Ok(())
}
fn identifier(args: &Value, name: &str) -> Result<String> {
    let v = field(args, name)?;
    valid_id(&v, name)?;
    Ok(v)
}
fn content_type(v: &str, combined: bool) -> Result<()> {
    if !matches!(v, "ebook" | "audiobook") && !(combined && v == "combined") {
        bail!("unsupported content_type");
    }
    Ok(())
}
fn integer(args: &Value, name: &str) -> Result<i64> {
    optional_i64(args, name)?.ok_or_else(|| anyhow!("{name} is required"))
}
fn boolean(args: &Value, name: &str) -> Result<bool> {
    args.get(name)
        .and_then(Value::as_bool)
        .ok_or_else(|| anyhow!("{name} must be a boolean"))
}
fn validate_priority(n: i64) -> Result<()> {
    if !(-1000..=1000).contains(&n) {
        bail!("priority must be between -1000 and 1000");
    }
    Ok(())
}
fn priority(args: &Value) -> Result<i64> {
    let n = integer(args, "priority")?;
    validate_priority(n)?;
    Ok(n)
}
fn strings(args: &Value, name: &str) -> Result<Vec<String>> {
    let items = args
        .get(name)
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("{name} must be a string array"))?;
    if !(1..=50).contains(&items.len()) {
        bail!("{name} must contain 1–50 entries");
    }
    let mut seen = std::collections::HashSet::new();
    items
        .iter()
        .map(|v| {
            let s = v
                .as_str()
                .ok_or_else(|| anyhow!("{name} must contain strings"))?;
            check_field(s, name)?;
            if !seen.insert(s) {
                bail!("{name} contains duplicates");
            }
            Ok(s.to_owned())
        })
        .collect()
}
fn ids(args: &Value, name: &str) -> Result<Vec<String>> {
    let values = strings(args, name)?;
    for v in &values {
        valid_id(v, name)?;
    }
    Ok(values)
}
fn dismiss_item(key: &str) -> Result<Value> {
    let (kind, id) = key
        .split_once(':')
        .ok_or_else(|| anyhow!("expected download:<id> or request:<id>"))?;
    if !matches!(kind, "download" | "request") {
        bail!("unsupported activity key type");
    }
    valid_id(id, "item_key")?;
    if kind == "request" && id.parse::<u64>().ok().filter(|n| *n > 0).is_none() {
        bail!("request activity key requires a positive ID");
    }
    Ok(json!({"item_type":kind,"item_key":key}))
}
fn page_query(args: &Value) -> Result<Vec<(&'static str, String)>> {
    let limit = optional_i64(args, "limit")?.unwrap_or(50);
    let offset = optional_i64(args, "offset")?.unwrap_or(0);
    if !(1..=100).contains(&limit) || offset < 0 {
        bail!("limit must be 1–100 and offset non-negative");
    }
    Ok(vec![
        ("limit", limit.to_string()),
        ("offset", offset.to_string()),
    ])
}
fn optional_query(
    args: &Value,
    keys: &[&'static str],
    query: &mut Vec<(&'static str, String)>,
) -> Result<()> {
    for &key in keys {
        if let Some(v) = optional_string(args, key)? {
            check_field(&v, key)?;
            query.push((key, v));
        }
    }
    Ok(())
}
/// Avoid returning provider credentials or direct download URLs in read tools.
fn scrub_sensitive(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.retain(|k, _| {
                !matches!(
                    k.to_ascii_lowercase().as_str(),
                    "api_key"
                        | "apikey"
                        | "token"
                        | "access_token"
                        | "refresh_token"
                        | "password"
                        | "authorization"
                        | "cookie"
                        | "cookies"
                        | "secret"
                        | "client_secret"
                        | "x-api-key"
                        | "api_token"
                        | "auth_token"
                        | "downloadurl"
                        | "headers"
                        | "download_url"
                        | "source_url"
                        | "calibre_web_url"
                        | "audiobook_library_url"
                        | "extra"
                )
            });
            for v in map.values_mut() {
                scrub_sensitive(v);
            }
        }
        Value::Array(rows) => {
            for v in rows {
                scrub_sensitive(v);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
#[path = "shelfmark_tests.rs"]
mod tests;
