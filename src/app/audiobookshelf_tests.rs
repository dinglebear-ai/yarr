use super::*;
#[test]
fn validate_progress_and_ids() {
    assert!(progress_path("../admin", None).is_err());
    assert!(progress_path("item-1", Some("a/b")).is_err());
    assert!(progress_body(101, 100).is_err());
    assert!(progress_body(-1, 100).is_err());
    assert_eq!(
        progress_body(50, 100).unwrap(),
        json!({"currentTime":50,"duration":100,"progress":0.5})
    );
    assert_eq!(progress_body(100, 100).unwrap()["isFinished"], true);
}
#[tokio::test]
async fn read_search_and_patch_match_http_contract() {
    use crate::{
        config::{ServiceConfig, ServiceKind, YarrConfig},
        yarr::YarrClient,
    };
    use axum::{
        Json, Router,
        extract::Query,
        http::HeaderMap,
        routing::{get, patch},
    };
    use std::collections::HashMap;
    let router = Router::new()
        .route(
            "/status",
            get(|| async { Json(json!({"serverVersion":"3.0.1"})) }),
        )
        .route(
            "/api/libraries",
            get(|headers: HeaderMap| async move {
                assert_eq!(headers["authorization"], "Bearer fixture");
                Json(json!({"libraries":[]}))
            }),
        )
        .route(
            "/api/libraries/lib-1/search",
            get(|Query(q): Query<HashMap<String, String>>| async move {
                assert_eq!(q["q"], "foo&limit=999");
                assert_eq!(q["limit"], "12");
                Json(json!({"book":[]}))
            }),
        )
        .route(
            "/api/me/progress/item-1/episode-1",
            patch(|Json(body): Json<Value>| async move {
                assert_eq!(
                    body,
                    json!({"duration":100,"currentTime":50,"progress":0.5})
                );
                "OK"
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let cfg = YarrConfig {
        services: vec![ServiceConfig {
            name: "books".into(),
            kind: ServiceKind::Audiobookshelf,
            base_url: format!("http://{addr}"),
            token: Some("fixture".into()),
            ..Default::default()
        }],
    };
    let svc = YarrService::new(YarrClient::new(&cfg).unwrap(), cfg);
    assert_eq!(
        svc.service_status("books").await.unwrap()["serverVersion"],
        "3.0.1"
    );
    assert_eq!(
        svc.abs_libraries("books").await.unwrap()["libraries"],
        json!([])
    );
    assert_eq!(
        svc.abs_search("books", "lib-1", "foo&limit=999", None)
            .await
            .unwrap()["book"],
        json!([])
    );
    assert_eq!(
        svc.abs_set_progress("books", "item-1", Some("episode-1"), 50, 100)
            .await
            .unwrap()["ok"],
        true
    );
    assert!(svc.api_get("books", "/api/me").await.is_err());
    server.abort();
}
