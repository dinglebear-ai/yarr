use super::*;
use rmcp::model::ContentBlock;

#[test]
fn stdio_url_is_local_absolute_only() {
    #[cfg(unix)]
    assert_eq!(
        ytdl_executable("stdio:///usr/local/bin/rytdl").unwrap(),
        PathBuf::from("/usr/local/bin/rytdl")
    );
    for bad in [
        "https://server/rytdl",
        "stdio://remote/path",
        "stdio:///usr/bin/rytdl?arg=x",
        "stdio:///usr/bin/rytdl#extra",
        "stdio:relative",
        "stdio://user:pass@localhost/x",
    ] {
        assert!(ytdl_executable(bad).is_err(), "accepted {bad}");
    }
}
#[test]
fn download_has_no_destination_override() {
    let args = download_args(
        "https://www.youtube.com/watch?v=abc123",
        Some("video"),
        None,
        Some(720),
        true,
    )
    .unwrap();
    assert_eq!(
        args,
        json!({"urls":"https://www.youtube.com/watch?v=abc123","mode":"video","max_height":720,"use_archive":true,"response_format":"json"})
    );
    for url in [
        "file:///tmp/x",
        "--exec=whoami",
        "https://user:pass@example.org/",
        "http:example.org",
        "https://127.0.0.1/watch?v=abc123",
        "https://www.youtube.com.example.org/watch?v=abc123",
        "https://www.youtube.com:444/watch?v=abc123",
        "https://www.youtube.com/redirect?q=http://localhost",
        "https://youtu.be/redirect/a",
        "https://user:pw@www.youtube.com/watch?v=abc123",
    ] {
        // url crate normalizes missing slash; validate_url must reject that too.
        assert!(
            download_args(url, None, None, None, false).is_err(),
            "accepted {url}"
        );
    }
    assert!(
        download_args(
            "https://www.youtube.com/watch?v=abc123",
            Some("invalid"),
            None,
            None,
            false
        )
        .is_err()
    );
    assert!(
        download_args(
            "https://www.youtube.com/watch?v=abc123",
            None,
            Some("unsafe"),
            None,
            false
        )
        .is_err()
    );
    assert!(
        download_args(
            "https://www.youtube.com/watch?v=abc123",
            None,
            None,
            Some(-1),
            false
        )
        .is_err()
    );
}
#[test]
fn limits_and_env_are_closed() {
    assert_eq!(bounded(None, 1, 25, 10, "limit").unwrap(), 10);
    assert!(bounded(Some(26), 1, 25, 10, "limit").is_err());
    assert!(allowed_env("YTDLP_TARGET_PATH"));
    assert!(allowed_env("PATH"));
    assert!(!allowed_env("YARR_MCP_TOKEN"));
    assert!(!allowed_env("AWS_SECRET_ACCESS_KEY"));
    assert!(!allowed_env("SSH_AUTH_SOCK"));
}
#[test]
fn result_decoding_preserves_json_and_sanitizes_error() {
    let good = CallToolResult::success(vec![ContentBlock::text("{\"total\":2}")]);
    assert_eq!(decode_result(good, false).unwrap(), json!({"total":2}));
    let bad = CallToolResult::error(vec![ContentBlock::text("SECRET")]);
    assert!(
        !decode_result(bad, true)
            .unwrap_err()
            .to_string()
            .contains("SECRET")
    );
    let bad = CallToolResult::success(vec![ContentBlock::text("non json")]);
    assert!(decode_result(bad, false).is_err());
}

// A minimal local shell-based MCP peer exercises actual initialize, initialized,
// tools/call, JSON response and subprocess shutdown, without Rytdl or network I/O.
#[cfg(unix)]
#[tokio::test]
async fn stats_uses_real_stdio_mcp_contract() {
    use crate::{
        config::{ServiceConfig, ServiceKind, YarrConfig},
        yarr::YarrClient,
    };
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir().unwrap();
    let executable = temp.path().join("fixture");
    std::fs::write(&executable, r#"#!/bin/sh
[ "$1" = serve ] || exit 7
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*) printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"fixture","version":"1"}}}\n' "$id" ;;
    *'"method":"tools/call"'*)
      case "$line" in
        *'"name":"youtube_stats"'*) printf '{"jsonrpc":"2.0","id":%s,"result":{"content":[{"type":"text","text":"{\\"total\\":3}"}]}}\n' "$id" ;;
        *) exit 9 ;;
      esac ;;
  esac
done
"#).unwrap();
    std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o700)).unwrap();
    let config = YarrConfig {
        services: vec![ServiceConfig {
            name: "test-ytdl".into(),
            kind: ServiceKind::Ytdl,
            base_url: format!("stdio://{}", executable.display()),
            ..Default::default()
        }],
    };
    let service = YarrService::new(YarrClient::new(&config).unwrap(), config);
    assert_eq!(
        service.ytdl_stats("test-ytdl", Some(0)).await.unwrap(),
        json!({"total":3})
    );
}
