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

#[tokio::test]
async fn every_new_curated_route_has_an_exact_wire_fixture() {
    use crate::config::YarrConfig;
    use crate::yarr::YarrClient;
    use axum::{Json, Router, body::to_bytes, extract::Request};
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let router=Router::new().fallback(move |request:Request|{
        let tx=tx.clone();
        async move{
            let (parts,body)=request.into_parts();
            assert_eq!(parts.headers["x-api-key"],"fixture-key");
            let body=to_bytes(body,64*1024).await.unwrap();
            let body=if body.is_empty(){Value::Null}else{serde_json::from_slice(&body).unwrap()};
            tx.send((parts.method.to_string(),parts.uri.to_string(),body)).unwrap();
            Json(json!({"ok":true,"api_key":"never-return","nested":{"download_url":"never-return","title":"safe"}}))
        }
    });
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
    let cases = [
        (
            ShelfmarkOperation::Health,
            json!({}),
            "GET",
            "/api/health",
            json!(null),
        ),
        (
            ShelfmarkOperation::Config,
            json!({}),
            "GET",
            "/api/config",
            json!(null),
        ),
        (
            ShelfmarkOperation::MetadataConfig,
            json!({}),
            "GET",
            "/api/metadata/config",
            json!(null),
        ),
        (
            ShelfmarkOperation::FieldOptions,
            json!({"field": "language"}),
            "GET",
            "/api/metadata/field-options?field=language",
            json!(null),
        ),
        (
            ShelfmarkOperation::Book,
            json!({"provider": "openlibrary", "book_id": "OL1W"}),
            "GET",
            "/api/metadata/book/openlibrary/OL1W",
            json!(null),
        ),
        (
            ShelfmarkOperation::BookTargets,
            json!({"provider": "openlibrary", "book_id": "OL1W"}),
            "GET",
            "/api/metadata/book/openlibrary/OL1W/targets",
            json!(null),
        ),
        (
            ShelfmarkOperation::BookTargetsBatch,
            json!({"provider": "openlibrary", "book_ids": ["OL1W", "OL2W"]}),
            "POST",
            "/api/metadata/book/openlibrary/targets/batch",
            json!({"book_ids": ["OL1W", "OL2W"]}),
        ),
        (
            ShelfmarkOperation::BookTargetSet,
            json!({"provider": "openlibrary", "book_id": "OL1W", "target": "reading", "selected": true}),
            "PUT",
            "/api/metadata/book/openlibrary/OL1W/targets",
            json!({"target": "reading", "selected": true}),
        ),
        (
            ShelfmarkOperation::QueueOrder,
            json!({}),
            "GET",
            "/api/queue/order",
            json!(null),
        ),
        (
            ShelfmarkOperation::Retry,
            json!({"id": "task-1"}),
            "POST",
            "/api/download/task-1/retry",
            json!(null),
        ),
        (
            ShelfmarkOperation::Priority,
            json!({"id": "task-1", "priority": 2}),
            "PUT",
            "/api/queue/task-1/priority",
            json!({"priority": 2}),
        ),
        (
            ShelfmarkOperation::Reorder,
            json!({"task_ids": ["task-1", "task-2"], "priorities": [2, 1]}),
            "POST",
            "/api/queue/reorder",
            json!({"book_priorities": {"task-1": 2, "task-2": 1}}),
        ),
        (
            ShelfmarkOperation::Activity,
            json!({}),
            "GET",
            "/api/activity/snapshot",
            json!(null),
        ),
        (
            ShelfmarkOperation::History,
            json!({}),
            "GET",
            "/api/activity/history?limit=50&offset=0",
            json!(null),
        ),
        (
            ShelfmarkOperation::Dismiss,
            json!({"item_key": "download:task-1"}),
            "POST",
            "/api/activity/dismiss",
            json!({"item_type": "download", "item_key": "download:task-1"}),
        ),
        (
            ShelfmarkOperation::DismissMany,
            json!({"item_keys": ["download:task-1", "request:2"]}),
            "POST",
            "/api/activity/dismiss-many",
            json!({"items": [{"item_type": "download", "item_key": "download:task-1"}, {"item_type": "request", "item_key": "request:2"}]}),
        ),
        (
            ShelfmarkOperation::ClearHistory,
            json!({}),
            "DELETE",
            "/api/activity/history",
            json!(null),
        ),
        (
            ShelfmarkOperation::RequestPolicy,
            json!({}),
            "GET",
            "/api/request-policy",
            json!(null),
        ),
        (
            ShelfmarkOperation::CancelRequest,
            json!({"request_id": 2}),
            "DELETE",
            "/api/requests/2",
            json!(null),
        ),
        (
            ShelfmarkOperation::RequestCounts,
            json!({}),
            "GET",
            "/api/admin/requests/count",
            json!(null),
        ),
        (
            ShelfmarkOperation::ReleaseSources,
            json!({}),
            "GET",
            "/api/release-sources",
            json!(null),
        ),
        (
            ShelfmarkOperation::Releases,
            json!({"provider": "openlibrary", "book_id": "OL1W"}),
            "GET",
            "/api/releases?provider=openlibrary&book_id=OL1W",
            json!(null),
        ),
        (
            ShelfmarkOperation::SourceRecord,
            json!({"source": "direct_download", "record_id": "record-1"}),
            "GET",
            "/api/release-sources/direct_download/records/record-1",
            json!(null),
        ),
        (
            ShelfmarkOperation::ReleaseInspect,
            json!({"source": "direct_download", "source_id": "abc123"}),
            "POST",
            "/api/releases/inspect",
            json!({"source": "direct_download", "source_id": "abc123"}),
        ),
        (
            ShelfmarkOperation::DownloadRelease,
            json!({"source": "direct_download", "source_id": "abc123", "title": "Public domain book", "content_type": "ebook"}),
            "POST",
            "/api/releases/download",
            json!({"source": "direct_download", "source_id": "abc123", "title": "Public domain book", "content_type": "ebook"}),
        ),
        (
            ShelfmarkOperation::CrossFormat,
            json!({}),
            "GET",
            "/api/admin/library/cross-format",
            json!(null),
        ),
        (
            ShelfmarkOperation::CrossFormatTagsPreview,
            json!({}),
            "POST",
            "/api/admin/library/cross-format/audiobookshelf-tags",
            json!({"dry_run": true}),
        ),
        (
            ShelfmarkOperation::CrossFormatTagsApply,
            json!({}),
            "POST",
            "/api/admin/library/cross-format/audiobookshelf-tags",
            json!({"dry_run": false}),
        ),
        (
            ShelfmarkOperation::SeriesGaps,
            json!({}),
            "GET",
            "/api/admin/series-gaps",
            json!(null),
        ),
        (
            ShelfmarkOperation::AdminRequests,
            json!({"status":"pending"}),
            "GET",
            "/api/admin/requests?limit=50&offset=0&status=pending",
            json!(null),
        ),
        (
            ShelfmarkOperation::ApproveRequest,
            json!({"request_id":2,"release_data":{"url":"ignored"}}),
            "POST",
            "/api/admin/requests/2/fulfil",
            json!({"manual_approval":true}),
        ),
        (
            ShelfmarkOperation::RejectRequest,
            json!({"request_id":2}),
            "POST",
            "/api/admin/requests/2/reject",
            json!({}),
        ),
        (
            ShelfmarkOperation::ReopenRequest,
            json!({"request_id":2}),
            "POST",
            "/api/admin/requests/2/reopen",
            json!({}),
        ),
        (
            ShelfmarkOperation::SeriesGapRequests,
            json!({"series_id":1,"provider_ids":["2"],"content_type":"ebook"}),
            "POST",
            "/api/admin/series-gaps/requests",
            json!({"items":[{"series_id":1,"provider_id":"2","content_type":"ebook"}]}),
        ),
        (
            ShelfmarkOperation::BatchRequests,
            json!({"provider":"hardcover","provider_ids":["2"],"titles":["Book"],"authors":["Author"],"content_type":"ebook","on_behalf_of_user_id":100}),
            "POST",
            "/api/requests/batch",
            json!({"requests":[{"book_data":{"title":"Book","author":"Author","provider":"hardcover","provider_id":"2","content_type":"ebook"},"context":{"source":"*","content_type":"ebook","request_level":"book"}}]}),
        ),
    ];
    for (op, args, method, path, body) in cases {
        let result = svc
            .shelfmark_operation("books", op, &args)
            .await
            .unwrap_or_else(|e| panic!("{op:?}: {e}"));
        assert_eq!(
            result,
            if matches!(
                op,
                ShelfmarkOperation::AdminRequests
                    | ShelfmarkOperation::ApproveRequest
                    | ShelfmarkOperation::RejectRequest
                    | ShelfmarkOperation::ReopenRequest
                    | ShelfmarkOperation::BatchRequests
            ) {
                json!({})
            } else {
                json!({"ok":true,"nested":{"title":"safe"}})
            },
            "{op:?}"
        );
        assert_eq!(
            rx.recv().await.unwrap(),
            (method.into(), path.into(), body),
            "{op:?}"
        );
    }
    for (op, args) in [
        (
            ShelfmarkOperation::Book,
            json!({"provider":"openlibrary","book_id":"../secret"}),
        ),
        (
            ShelfmarkOperation::DownloadRelease,
            json!({"source":"direct_download","source_id":"http://localhost/secret","title":"x","content_type":"ebook"}),
        ),
        (ShelfmarkOperation::History, json!({"limit":0})),
        (
            ShelfmarkOperation::Reorder,
            json!({"task_ids":["task-1"],"priorities":[1,2]}),
        ),
        (
            ShelfmarkOperation::BookTargetSet,
            json!({"provider":"openlibrary","book_id":"OL1W","target":"reading","selected":"false"}),
        ),
        (ShelfmarkOperation::Dismiss, json!({"item_key":"request:0"})),
        (ShelfmarkOperation::AdminRequests, json!({"limit":101})),
        (ShelfmarkOperation::ApproveRequest, json!({"request_id":0})),
        (
            ShelfmarkOperation::SeriesGapRequests,
            json!({"series_id":1,"provider_ids":["http://host"],"content_type":"ebook"}),
        ),
        (
            ShelfmarkOperation::BatchRequests,
            json!({"provider":"hardcover","provider_ids":["2"],"titles":["Book","Other"],"authors":["Author"],"content_type":"ebook"}),
        ),
    ] {
        assert!(
            svc.shelfmark_operation("books", op, &args).await.is_err(),
            "{op:?}"
        );
        assert!(rx.try_recv().is_err());
    }
    server.abort();
}

#[test]
fn admin_projection_removes_all_identity_and_unreviewed_fields() {
    let input = json!([{"id": 1, "status":"pending", "user_id":2, "reviewed_by":3, "reviewer":"x", "arbitrary":"secret", "book_data":{"title":"Book","provider_id":"123","provider":"hardcover","extra":{"token":"x"},"author":"Author"}}]);
    assert_eq!(
        project_request_rows(input),
        json!([{"id":1,"status":"pending","book_data":{"title":"Book","provider_id":"123","provider":"hardcover","author":"Author"}}])
    );
}

#[test]
fn batch_projection_preserves_mixed_download_and_request_outcomes() {
    let result = project_request_rows(
        json!([{"id": 1, "status":"pending","user_id":5},{"kind":"download","status":"queued","title":"Public domain book","priority":0,"source":"fixture","source_id":"opaque-123","content_type":"ebook","user_id":5}]),
    );
    assert_eq!(
        result,
        json!([{"id":1,"status":"pending"},{"kind":"download","status":"queued","title":"Public domain book","priority":0,"source":"fixture","source_id":"opaque-123","content_type":"ebook"}])
    );
}
