use super::*;
use crate::config::{ServiceConfig, ServiceKind};
use crate::yarr::helpers::validate_service_path;

#[test]
fn shelfmark_generic_paths_are_narrow() {
    let kind = ServiceKind::Shelfmark;
    assert!(validate_service_path(kind, "/api/health").is_ok());
    assert!(validate_service_path(kind, "/api/stats").is_ok());
    assert!(validate_service_path(kind, "/api/restart").is_err());
    assert!(validate_service_path(kind, "/api/admin/settings").is_err());
}

#[test]
fn search_query_is_encoded() {
    let cfg = ServiceConfig {
        name: "shelfmark".into(),
        kind: ServiceKind::Shelfmark,
        base_url: "https://example.invalid".into(),
        ..Default::default()
    };
    let url = build_operation_url(
        &cfg,
        "/api/metadata/search",
        &[],
        &[("query", "title&limit=999".into())],
    )
    .unwrap();
    assert_eq!(
        url.query_pairs().collect::<Vec<_>>(),
        vec![("query".into(), "title&limit=999".into())]
    );
}

#[tokio::test]
async fn metadata_and_queue_use_expected_auth_and_paths() {
    use crate::config::YarrConfig;
    use crate::yarr::YarrClient;
    use axum::{Json, Router, extract::Query, http::HeaderMap, routing::get};
    use serde_json::json;
    use std::collections::HashMap;
    let router = Router::new()
        .route(
            "/api/metadata/search",
            get(
                |headers: HeaderMap, Query(q): Query<HashMap<String, String>>| async move {
                    assert_eq!(headers["x-api-key"], "fixture-key");
                    assert_eq!(q["query"], "title&provider=bad");
                    assert_eq!(q["provider"], "openlibrary");
                    assert_eq!(q["limit"], "10");
                    assert_eq!(q["page"], "2");
                    assert_eq!(q["content_type"], "ebook");
                    assert_eq!(q.len(), 5);
                    Json(json!({"results":[]}))
                },
            ),
        )
        .route(
            "/api/status",
            get(|headers: HeaderMap| async move {
                assert_eq!(headers["x-api-key"], "fixture-key");
                Json(json!({"queued":[]}))
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    let cfg = YarrConfig {
        services: vec![ServiceConfig {
            name: "books".into(),
            kind: ServiceKind::Shelfmark,
            base_url: format!("http://{addr}"),
            api_key: Some("fixture-key".into()),
            ..Default::default()
        }],
    };
    let svc = YarrService::new(YarrClient::new(&cfg).unwrap(), cfg);
    let result = svc
        .shelfmark_search(
            "books",
            "title&provider=bad",
            Some("openlibrary"),
            Some("ebook"),
            Some(10),
            Some(2),
        )
        .await
        .unwrap();
    assert_eq!(result, json!({"results":[]}));
    assert_eq!(
        svc.shelfmark_queue("books").await.unwrap(),
        json!({"queued":[]})
    );
    assert!(
        svc.shelfmark_search("books", "x", None, Some("unknown"), None, None)
            .await
            .is_err()
    );
    assert!(
        svc.shelfmark_search("books", "x", None, None, Some(101), None)
            .await
            .is_err()
    );
    assert!(svc.shelfmark_cancel("books", "../x").await.is_err());
    assert!(svc.api_get("books", "/api/restart").await.is_err());
    server.abort();
}

#[tokio::test]
async fn book_request_sends_exact_metadata_policy_payload() {
    use crate::config::YarrConfig;
    use crate::yarr::YarrClient;
    use axum::{Json, Router, http::HeaderMap, routing::post};
    use serde_json::json;
    let router = Router::new().route("/api/requests", post(|headers: HeaderMap, Json(body): Json<Value>| async move {
        assert_eq!(headers["x-api-key"], "fixture-key");
        assert_eq!(body, json!({
            "book_data":{"title":"A Christmas Carol","author":"Charles Dickens","provider":"openlibrary","provider_id":"OL1W","content_type":"ebook"},
            "context":{"source":"*","content_type":"ebook","request_level":"book"},
            "note":"fixture note"
        }));
        (axum::http::StatusCode::CREATED, Json(json!({"id":1,"status":"pending"})))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    let cfg = YarrConfig {
        services: vec![ServiceConfig {
            name: "books".into(),
            kind: ServiceKind::Shelfmark,
            base_url: format!("http://{addr}"),
            api_key: Some("fixture-key".into()),
            ..Default::default()
        }],
    };
    let svc = YarrService::new(YarrClient::new(&cfg).unwrap(), cfg);
    let result = svc
        .shelfmark_add_request(
            "books",
            BookRequest {
                title: "A Christmas Carol",
                author: "Charles Dickens",
                provider: "openlibrary",
                provider_id: "OL1W",
                content_type: "ebook",
                source: None,
                note: Some("fixture note"),
            },
        )
        .await
        .unwrap();
    assert_eq!(result["status"], "pending");
    server.abort();
}
