use std::sync::atomic::Ordering;

use super::super::{authenticated_mcp_call, counting_state, json};
use crate::{actions::WRITE_SCOPE, config::ToolMode};

#[tokio::test]
async fn atomic_calls_keep_existing_scope_and_destructive_gates() {
    let (mut state, calls, server) = counting_state(ToolMode::Atomic).await;
    let request = |name: &str, arguments| {
        json!({
            "jsonrpc":"2.0", "id":1, "method":"tools/call",
            "params":{"name":name,"arguments":arguments},
        })
    };

    // A valid read reaches the fixture. Spoofing the fixed operation and
    // requesting a write with the read-only token both fail before upstream.
    for (name, args) in [
        ("sonarr__service_status", json!({"action":"api_delete"})),
        ("sonarr__op__delete_series_by_id", json!({"id":1})),
        ("sonarr__op__get_series", json!({})), // generated op retains write scope
    ] {
        let rejected =
            authenticated_mcp_call(state.clone(), "read-token", request(name, args)).await;
        assert!(rejected.get("error").is_some(), "{rejected}");
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let read = authenticated_mcp_call(
        state.clone(),
        "read-token",
        request("sonarr__service_status", json!({})),
    )
    .await;
    assert_eq!(read["result"]["isError"], false, "{read}");
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    state.config.static_token_scopes.push(WRITE_SCOPE.into());
    let get = authenticated_mcp_call(
        state.clone(),
        "read-token",
        request("sonarr__op__get_series", json!({})),
    )
    .await;
    assert_eq!(get["result"]["isError"], false, "{get}");
    assert_eq!(calls.load(Ordering::SeqCst), 2);

    // An unconfirmed destructive named operation is denied for legacy peers
    // (no client elicitation capability); it never reaches the upstream.
    let delete = authenticated_mcp_call(
        state,
        "read-token",
        request("sonarr__op__delete_series_by_id", json!({"id":1})),
    )
    .await;
    assert!(!delete.is_null());
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    server.abort();
}

#[tokio::test]
async fn authenticated_atomic_discovery_exposes_only_configured_typed_operations() {
    let (state, calls, server) = counting_state(ToolMode::Atomic).await;
    let response = authenticated_mcp_call(
        state.clone(),
        "read-token",
        json!({
            "jsonrpc":"2.0","id":2,"method":"tools/list"
        }),
    )
    .await;
    let first_page = response["result"]["tools"].as_array().unwrap();
    assert!(!first_page.is_empty());
    assert!(first_page.iter().all(|tool| {
        tool["name"]
            .as_str()
            .is_some_and(|name| name.starts_with("sonarr__"))
            && tool["description"]
                .as_str()
                .is_some_and(|description| !description.is_empty())
            && tool["inputSchema"]["type"] == "object"
            && tool["annotations"]["readOnlyHint"].is_boolean()
    }));
    assert!(response["result"]["nextCursor"].is_string());
    let cursor = response["result"]["nextCursor"].clone();
    let next = authenticated_mcp_call(
        state.clone(),
        "read-token",
        json!({
            "jsonrpc":"2.0","id":3,"method":"tools/list","params":{"cursor":cursor}
        }),
    )
    .await;
    assert_ne!(next["result"]["tools"][0]["name"], first_page[0]["name"]);
    let resource = authenticated_mcp_call(state,"read-token",json!({
        "jsonrpc":"2.0","id":4,"method":"resources/read","params":{"uri":"yarr://schema/mcp-tool"}
    })).await;
    let index: serde_json::Value =
        serde_json::from_str(resource["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(index["mode"], "atomic");
    assert!(index["toolCount"].as_u64().unwrap() >= 234);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    server.abort();
}
