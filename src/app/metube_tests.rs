use super::*;
#[test]
fn add_body_uses_only_typed_allowed_fields() {
    assert_eq!(
        add_body(
            "https://youtu.be/abc123",
            Some("video"),
            Some("mp4"),
            Some("720"),
            true
        )
        .unwrap(),
        json!({"url":"https://youtu.be/abc123","download_type":"video","codec":"auto","format":"mp4","quality":"720","auto_start":false,"playlist_item_limit":1})
    );
    assert!(
        add_body(
            "https://youtu.be/abc123",
            Some("audio"),
            Some("m4a"),
            Some("320"),
            false
        )
        .is_err()
    );
    assert!(
        add_body(
            "https://youtu.be/abc123",
            Some("video"),
            Some("mp3"),
            None,
            false
        )
        .is_err()
    );
}
#[test]
fn rejects_arbitrary_urls_and_redirects() {
    for url in [
        "http://localhost/video",
        "https://www.youtube.com/redirect?q=http://localhost",
        "https://www.youtube.com:444/watch?v=abc123",
        "https://www.youtube.com.example.org/watch?v=abc123",
        "https://user:pw@www.youtube.com/watch?v=abc123",
    ] {
        assert!(validate_url(url).is_err(), "accepted {url}");
    }
    assert!(validate_url("https://www.youtube.com/watch?v=abc123").is_ok());
    assert!(validate_url("https://youtu.be/abc123").is_ok());
}
#[test]
fn id_requires_exact_nonempty_value() {
    assert!(validate_id("").is_err());
    assert!(validate_id("foo\n").is_err());
    assert!(validate_id("abc123").is_ok());
}

#[tokio::test]
async fn interacts_with_mock_http_and_rejects_application_failure() {
    use crate::{
        config::{ServiceConfig, ServiceKind, YarrConfig},
        yarr::YarrClient,
    };
    use axum::{
        Json, Router,
        http::HeaderMap,
        routing::{get, post},
    };
    let router=Router::new()
  .route("/version",get(||async{Json(json!({"version":"fixture"}))}))
  .route("/history",get(|headers:HeaderMap|async move{assert_eq!(headers["authorization"],"Bearer fixture"); "{\"queue\":[],\"done\":[],\"pending\":[]}"}))
  .route("/add",post(|Json(body):Json<Value>|async move {assert_eq!(body,json!({"url":"https://youtu.be/abc123","download_type":"video","codec":"auto","format":"any","quality":"best","auto_start":false,"playlist_item_limit":1}));Json(json!({"status":"ok"}))}))
  .route("/start",post(|Json(body):Json<Value>|async move{assert_eq!(body,json!({"ids":["x"]}));Json(json!({"status":"error","msg":"not queued"}))}))
  .route("/delete",post(|Json(body):Json<Value>|async move {assert_eq!(body["ids"],json!(["abc123"]));assert_eq!(body["delete_files"],false);assert!(matches!(body["where"].as_str(),Some("queue"|"done"))); Json(json!({"status":"ok"}))}));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let cfg = YarrConfig {
        services: vec![ServiceConfig {
            name: "media".into(),
            kind: ServiceKind::Metube,
            base_url: format!("http://{address}"),
            token: Some("fixture".into()),
            ..Default::default()
        }],
    };
    let svc = YarrService::new(YarrClient::new(&cfg).unwrap(), cfg);
    assert_eq!(
        svc.service_status("media").await.unwrap()["version"],
        "fixture"
    );
    assert_eq!(
        svc.metube_history("media").await.unwrap()["queue"],
        json!([])
    );
    assert_eq!(
        svc.metube_add("media", "https://youtu.be/abc123", None, None, None, true)
            .await
            .unwrap()["status"],
        "ok"
    );
    assert!(svc.metube_start("media", "x").await.is_err());
    assert!(svc.metube_cancel("media", "abc123").await.is_ok());
    assert!(svc.metube_clear("media", "abc123").await.is_ok());
    assert!(
        svc.api_post("media", "/upload-cookies", json!({}))
            .await
            .is_err()
    );
    task.abort();
}
