use crate::testing::loopback_state;
use serde_json::json;

#[tokio::test]
async fn yarr_tool_dispatches_codemode() {
    // The single `yarr` tool takes only `code` and runs it as the codemode action.
    let state = loopback_state();
    let value = super::execute_tool_without_peer_for_test(
        &state,
        "yarr",
        json!({ "code": "async () => 6 * 7" }),
    )
    .await
    .unwrap();
    assert_eq!(value["result"], 42);
}

#[tokio::test]
async fn help_dispatch_returns_object() {
    let state = loopback_state();
    let value =
        super::execute_tool_without_peer_for_test(&state, "sonarr", json!({"action": "help"}))
            .await
            .unwrap();
    assert!(value.is_object());
}

#[tokio::test]
async fn service_tool_injects_service_argument() {
    let state = loopback_state();
    let result = super::execute_tool_without_peer_for_test(
        &state,
        "sonarr",
        json!({"action": "service_status"}),
    )
    .await;
    if let Err(err) = result {
        assert!(
            !err.to_string().contains("service"),
            "service-named tool should inject service arg: {err}"
        );
    }
}

#[test]
fn destructive_targets_bind_the_exact_operation() {
    let state = loopback_state();
    let first = crate::actions::YarrAction::ApiDelete {
        service: "sonarr".to_owned(),
        path: "/api/v3/series/1".to_owned(),
        body: None,
    };
    let second = crate::actions::YarrAction::ApiDelete {
        service: "sonarr".to_owned(),
        path: "/api/v3/series/2".to_owned(),
        body: None,
    };

    let first_target = super::destructive_target(&state, &first).unwrap();
    let second_target = super::destructive_target(&state, &second).unwrap();
    assert_ne!(first_target, second_target);
    assert!(first_target.contains("/api/v3/series/1"));
}

#[test]
fn canonical_target_json_sorts_object_keys() {
    let left = json!({"z": 1, "a": {"y": 2, "b": 3}});
    let right = json!({"a": {"b": 3, "y": 2}, "z": 1});
    assert_eq!(super::canonical_json(&left), super::canonical_json(&right));
}

#[test]
fn confirmed_target_budget_is_occurrence_bounded() {
    let target = "{\"action\":\"api_delete\"}".to_owned();
    let budget = super::target_budget(vec![target.clone()]);
    let budget = std::sync::Mutex::new(budget);

    assert!(super::consume_confirmed_target(&budget, &target).is_ok());
    assert!(super::consume_confirmed_target(&budget, &target).is_err());
}

#[test]
fn target_budget_preserves_duplicate_confirmation_counts() {
    let budget = super::target_budget(vec!["x".to_owned(), "x".to_owned(), "y".to_owned()]);
    assert_eq!(budget.get("x"), Some(&2));
    assert_eq!(budget.get("y"), Some(&1));
}

#[test]
fn plex_confirmation_binds_exact_removal_targets_but_not_subtitles() {
    use crate::config::{ServiceConfig, ServiceKind, YarrConfig};
    let mut state = loopback_state();
    let config = YarrConfig {
        services: vec![ServiceConfig {
            name: "living_room".into(),
            kind: ServiceKind::Plex,
            base_url: "http://localhost:1".into(),
            token: Some("test".into()),
            ..ServiceConfig::default()
        }],
    };
    state.service =
        crate::app::YarrService::new(crate::yarr::YarrClient::new(&config).unwrap(), config);
    let target = |op: &str, args| {
        super::direct_destructive_target(&state, "living_room", "op", &json!({"op":op,"args":args}))
    };
    let a = target("empty_trash", json!({"sectionId":1})).unwrap();
    let b = target("empty_trash", json!({"sectionId":2})).unwrap();
    assert_ne!(a, b);
    assert!(
        target(
            "delete_collection_item",
            json!({"collectionId":"1","itemId":"2"})
        )
        .is_ok()
    );
    assert!(target("download_subtitles", json!({"ids":"42","key":"x"})).is_err());
}
