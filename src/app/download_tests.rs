use crate::app::YarrService;
use crate::config::{ServiceConfig, ServiceKind, YarrConfig};
use crate::yarr::YarrClient;

fn service_with(kinds: &[(&str, ServiceKind)]) -> YarrService {
    let services = kinds
        .iter()
        .map(|(name, kind)| ServiceConfig {
            name: (*name).into(),
            kind: *kind,
            base_url: "http://localhost:1".into(),
            api_key: Some("test".into()),
            ..ServiceConfig::default()
        })
        .collect();
    let config = YarrConfig { services };
    let client = YarrClient::new(&config).expect("client builds");
    YarrService::new(client, config)
}

#[tokio::test]
async fn queue_rejects_non_download_kind() {
    // plex is MediaServer, not DownloadClient — the capability check must reject
    // it before any request is built (wrong-capability reject).
    let svc = service_with(&[("plex", ServiceKind::Plex)]);
    let err = svc
        .download_queue("plex")
        .await
        .expect_err("download_queue on plex must be rejected");
    assert!(
        err.to_string().contains("DownloadClient"),
        "error should mention the DownloadClient capability, got: {err}"
    );
}

#[tokio::test]
async fn add_pause_resume_remove_reject_non_download_kind() {
    // All DownloadClient writes (including the destructive `remove`) run
    // immediately now, so the capability check is the first gate: a
    // non-download kind (plex) is rejected before any request is built.
    let svc = service_with(&[("plex", ServiceKind::Plex)]);
    for err in [
        svc.download_add("plex", "http://x/a.nzb").await,
        svc.download_pause("plex", Some("h")).await,
        svc.download_resume("plex", Some("h")).await,
        svc.download_remove("plex", "h", false).await,
    ] {
        let msg = err.expect_err("write op on plex must reject").to_string();
        assert!(msg.contains("DownloadClient"), "got: {msg}");
    }
}

#[tokio::test]
async fn metube_downloader_uses_named_instance_and_exact_state_without_deleting_files() {
    use axum::{Json, Router, body::to_bytes, extract::Request};
    use serde_json::{Value, json};
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(String, String, Value)>();
    let router = Router::new().fallback(move |request: Request| {
        let tx=tx.clone();
        async move {
            let (parts,body)=request.into_parts();
            assert_eq!(parts.headers["authorization"],"Bearer named-fixture");
            let body=to_bytes(body,64*1024).await.unwrap();
            let body=if body.is_empty(){Value::Null}else{serde_json::from_slice(&body).unwrap()};
            let path=parts.uri.path().to_owned();
            tx.send((parts.method.to_string(),path.clone(),body)).unwrap();
            let response=match path.as_str(){
                "/history"=>json!({"queue":[{"id":"q1","title":"queued","status":"queued","video_password":"secret"}],
                    "pending":[{"id":"p1","title":"pending","status":"pending","ytdl_options_overrides":{"cookiefile":"secret"}}],
                    "done":[{"id":"d1","title":"done"}]}),
                "/start"|"/delete"|"/add"=>json!({"status":"ok"}),
                _=>panic!("unexpected request {path}"),
            };
            Json(response)
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    let cfg = YarrConfig {
        services: vec![
            ServiceConfig {
                name: "videos".into(),
                kind: ServiceKind::Metube,
                base_url: format!("http://{addr}"),
                token: Some("named-fixture".into()),
                ..Default::default()
            },
            ServiceConfig {
                name: "other-videos".into(),
                kind: ServiceKind::Metube,
                base_url: "http://127.0.0.1:1".into(),
                ..Default::default()
            },
        ],
    };
    let svc = YarrService::new(YarrClient::new(&cfg).unwrap(), cfg);
    assert!(
        svc.download_queue("metube")
            .await
            .unwrap_err()
            .to_string()
            .contains("ambiguous")
    );
    let q = svc.download_queue("videos").await.unwrap();
    assert_eq!(
        q,
        json!({"queue":[{"id":"q1","title":"queued","status":"queued"}],"pending":[{"id":"p1","title":"pending","status":"pending"}]})
    );
    assert_eq!(
        rx.recv().await.unwrap(),
        ("GET".into(), "/history".into(), Value::Null)
    );
    assert!(
        svc.download_add("videos", "https://youtu.be/abc123")
            .await
            .is_ok()
    );
    assert_eq!(
        rx.recv().await.unwrap(),
        (
            "POST".into(),
            "/add".into(),
            json!({"url":"https://youtu.be/abc123","download_type":"video","codec":"auto","format":"any","quality":"best","auto_start":true,"playlist_item_limit":1})
        )
    );
    assert!(
        svc.download_add("videos", "http://127.0.0.1/private")
            .await
            .is_err()
    );
    assert!(svc.download_pause("videos", Some("q1")).await.is_err());
    assert!(svc.download_resume("videos", None).await.is_err());
    assert!(svc.download_remove("videos", "q1", true).await.is_err());
    assert!(
        rx.try_recv().is_err(),
        "unsupported operations must not call upstream"
    );
    assert!(svc.download_resume("videos", Some("q1")).await.is_err());
    assert_eq!(rx.recv().await.unwrap().1, "/history");
    assert!(rx.try_recv().is_err());
    assert!(
        svc.download_resume("videos", Some("p1")).await.unwrap()["submitted"]
            .as_bool()
            .unwrap()
    );
    assert_eq!(rx.recv().await.unwrap().1, "/history");
    assert_eq!(
        rx.recv().await.unwrap(),
        ("POST".into(), "/start".into(), json!({"ids":["p1"]}))
    );
    assert!(
        svc.download_remove("videos", "d1", false)
            .await
            .unwrap_err()
            .to_string()
            .contains("may delete files")
    );
    assert_eq!(rx.recv().await.unwrap().1, "/history");
    assert!(
        svc.download_remove("videos", "missing", false)
            .await
            .is_err()
    );
    assert_eq!(rx.recv().await.unwrap().1, "/history");
    assert!(rx.try_recv().is_err());
    assert!(
        svc.download_remove("videos", "q1", false).await.unwrap()["submitted"]
            .as_bool()
            .unwrap()
    );
    assert_eq!(rx.recv().await.unwrap().1, "/history");
    assert_eq!(
        rx.recv().await.unwrap(),
        (
            "POST".into(),
            "/delete".into(),
            json!({"ids":["q1"],"where":"queue","delete_files":false})
        )
    );
    assert!(rx.try_recv().is_err());
    task.abort();
}
