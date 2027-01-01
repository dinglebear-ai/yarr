//! Redaction and narrow request-response projections.
use super::valid_id;
use serde_json::Value;

/// Allowlist only request and book metadata, never requester/reviewer identities.
pub(super) fn project_request_rows(value: Value) -> Value {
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

pub(super) fn scrub_request_identity(value: &mut Value) {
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

/// Avoid returning provider credentials or direct download URLs in read tools.
pub(super) fn scrub_sensitive(value: &mut Value) {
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
#[path = "response_tests.rs"]
mod tests;
