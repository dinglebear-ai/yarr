use crate::app::YarrService;
use crate::config::{ServiceConfig, ServiceKind, YarrConfig};
use crate::yarr::{YarrClient, query_get, slim};
use serde_json::json;

use super::{QUEUE_FIELDS, SAB_API};

fn sab_config() -> ServiceConfig {
    ServiceConfig {
        name: "sabnzbd".into(),
        kind: ServiceKind::Sabnzbd,
        base_url: "http://localhost:8080".into(),
        api_key: Some("secret".into()),
        ..ServiceConfig::default()
    }
}

fn sab_config_at(base_url: &str) -> ServiceConfig {
    ServiceConfig {
        base_url: base_url.into(),
        ..sab_config()
    }
}

fn sab_service(config: ServiceConfig) -> YarrService {
    let cfg = YarrConfig {
        services: vec![config],
    };
    let client = YarrClient::new(&cfg).unwrap();
    YarrService::new(client, cfg)
}

/// Single-request TCP stub returning a small JSON body; hands the request line
/// (`GET path HTTP/1.1`) back so a test can assert what the REAL method put on the
/// wire (SAB is a `?mode=` GET API, so the assertion is on the query string).
fn stub_get(body: &'static str) -> (String, std::sync::mpsc::Receiver<String>) {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test server");
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut request_line = String::new();
        reader.read_line(&mut request_line).unwrap();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" || line == "\n" {
                break;
            }
        }
        tx.send(request_line.trim_end().to_string()).unwrap();
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let _ = stream.flush();
    });
    (format!("http://{addr}"), rx)
}

#[test]
fn queue_uses_mode_query_and_json_output() {
    // SAB is a ?mode= query API — never a /api/v2 REST path.
    let url = query_get(&sab_config(), SAB_API, &[("mode", "queue")]).expect("url builds");
    let query = url.query().expect("query present");
    assert!(
        query.contains("mode=queue"),
        "expected mode=queue, got: {query}"
    );
    assert!(
        query.contains("output=json"),
        "SAB forces output=json: {query}"
    );
    assert!(query.contains("apikey=secret"), "apikey injected: {query}");
    assert_eq!(url.path(), "/api");
}

#[test]
fn add_uses_addurl_mode_with_percent_encoded_name() {
    // A url with reserved chars must be percent-encoded by query_get, never
    // format!'d into the path (S6: no second-parameter injection).
    let url = query_get(
        &sab_config(),
        SAB_API,
        &[("mode", "addurl"), ("name", "http://x/a?b=c&d=e")],
    )
    .expect("url builds");
    let query = url.query().expect("query present");
    assert!(query.contains("mode=addurl"), "got: {query}");
    // The raw `&d=e` must be encoded so it cannot become its own query pair.
    assert!(query.contains("name=http"), "name param present: {query}");
    assert!(
        query.contains("%3F") && query.contains("%26"),
        "both reserved chars (? and &) must be percent-encoded: {query}"
    );
    // Exactly one `mode=` pair — no injection of a second mode.
    assert_eq!(
        query.matches("mode=").count(),
        1,
        "single mode pair: {query}"
    );
}

#[tokio::test]
async fn remove_with_delete_files_sends_del_files_on_the_wire() {
    // Call the REAL remove() against a stub and assert del_files=1 is on the wire.
    let (base, rx) = stub_get(r#"{"status":true,"nzo_ids":["SABnzbd_nzo_x"]}"#);
    let config = sab_config_at(&base);
    let svc = sab_service(config.clone());
    let _ = super::remove(&svc, &config, "SABnzbd_nzo_x", true)
        .await
        .unwrap();
    let line = rx.recv().unwrap();
    assert!(line.starts_with("GET /api?"), "SAB ?mode= GET: {line}");
    assert!(line.contains("mode=queue"), "{line}");
    assert!(line.contains("name=delete"), "{line}");
    assert!(line.contains("value=SABnzbd_nzo_x"), "{line}");
    assert!(
        line.contains("del_files=1"),
        "del_files on the wire: {line}"
    );
}

#[tokio::test]
async fn remove_without_delete_files_omits_del_files_on_the_wire() {
    let (base, rx) = stub_get(r#"{"status":true,"nzo_ids":["SABnzbd_nzo_x"]}"#);
    let config = sab_config_at(&base);
    let svc = sab_service(config.clone());
    let _ = super::remove(&svc, &config, "SABnzbd_nzo_x", false)
        .await
        .unwrap();
    let line = rx.recv().unwrap();
    assert!(
        !line.contains("del_files"),
        "no del_files by default: {line}"
    );
}

#[test]
fn queue_slim_keeps_expected_fields() {
    let slots = json!([{
        "nzo_id": "SABnzbd_nzo_a",
        "filename": "Ubuntu.iso",
        "status": "Downloading",
        "percentage": "42",
        "mb": "700",
        "mbleft": "406",
        "timeleft": "0:05:00",
        "cat": "software",
        "priority": "Normal",
        "internal": "drop me"
    }]);
    let slimmed = slim(slots, QUEUE_FIELDS);
    let row = &slimmed[0];
    assert_eq!(row["nzo_id"], "SABnzbd_nzo_a");
    assert_eq!(row["filename"], "Ubuntu.iso");
    assert_eq!(row["percentage"], "42");
    assert!(row.get("internal").is_none(), "bulky fields dropped");
}

#[tokio::test]
async fn history_sends_filters_and_keeps_completion_diagnostics() {
    let (base, rx) = stub_get(
        r#"{"history":{"slots":[{"nzo_id":"x","name":"Example","storage":"/data/example","fail_message":"not enough space","stage_log":[{}]}],"ppslots":0,"noofslots":9}}"#,
    );
    let svc = sab_service(sab_config_at(&base));
    let data = svc.download_history("sabnzbd", 2, 7, true).await.unwrap();
    let line = rx.recv().unwrap();
    for q in [
        "mode=history",
        "start=2",
        "limit=7",
        "failed_only=1",
        "output=json",
    ] {
        assert!(line.contains(q), "{line}");
    }
    assert_eq!(data["noofslots"], 9);
    assert_eq!(data["slots"][0]["storage"], "/data/example");
    assert_eq!(data["slots"][0]["fail_message"], "not enough space");
    assert!(data["slots"][0].get("stage_log").is_none());
}

#[tokio::test]
async fn history_validates_paging_and_rejects_error_envelopes() {
    let (base, rx) = stub_get(r#"{"status":false}"#);
    let svc = sab_service(sab_config_at(&base));
    for (start, limit) in [(-1, 1), (0, 0), (0, 501)] {
        let e = svc
            .download_history("sabnzbd", start, limit, false)
            .await
            .unwrap_err();
        assert!(e.to_string().contains("limit"));
    }
    let e = svc
        .download_history("sabnzbd", 0, 1, false)
        .await
        .unwrap_err();
    assert!(rx.recv().unwrap().contains("failed_only=0"));
    assert!(e.to_string().contains("history.slots"));
}

#[tokio::test]
async fn remove_rejects_partial_missing_or_inconsistent_receipts() {
    for body in [
        r#"{"status":true,"nzo_ids":["x"]}"#,
        r#"{"status":true}"#,
        r#"{"status":false,"nzo_ids":["x","y"]}"#,
        r#"{"status":true,"nzo_ids":["x","z"]}"#,
    ] {
        let (base, _rx) = stub_get(body);
        let svc = sab_service(sab_config_at(&base));
        let err = svc
            .download_remove("sabnzbd", "x,y", false)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("check the queue"));
    }
    let (base, _rx) = stub_get(r#"{"status":true,"nzo_ids":["y","x"]}"#);
    let svc = sab_service(sab_config_at(&base));
    assert!(
        svc.download_remove("sabnzbd", "ALL", false)
            .await
            .unwrap_err()
            .to_string()
            .contains("explicit")
    );
    assert!(svc.download_remove("sabnzbd", "x,y", false).await.is_ok());
}

#[tokio::test]
async fn mutations_require_positive_and_exact_receipts() {
    let (base, _rx) = stub_get(r#"{"status":false}"#);
    assert!(
        sab_service(sab_config_at(&base))
            .download_add("sabnzbd", "https://example.invalid/public-domain.nzb")
            .await
            .is_err()
    );
    let (base, _rx) = stub_get(r#"{"status":true,"nzo_ids":["x"]}"#);
    assert!(
        sab_service(sab_config_at(&base))
            .download_pause("sabnzbd", Some("x,y"))
            .await
            .is_err()
    );
    let (base, _rx) = stub_get(r#"{"status":true,"nzo_ids":["y","x"]}"#);
    assert!(
        sab_service(sab_config_at(&base))
            .download_resume("sabnzbd", Some("x,y"))
            .await
            .is_ok()
    );
    let (base, _rx) = stub_get(r#"{"status":true}"#);
    assert!(
        sab_service(sab_config_at(&base))
            .download_pause("sabnzbd", None)
            .await
            .is_ok()
    );
}
