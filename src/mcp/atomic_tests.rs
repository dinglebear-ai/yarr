use super::*;
use crate::{
    app::YarrService,
    config::{McpConfig, ServiceConfig, ToolMode, YarrConfig},
    server::AuthPolicy,
    yarr::YarrClient,
};

fn configured_state() -> AppState {
    let config = YarrConfig {
        services: ServiceKind::ALL
            .iter()
            .map(|kind| ServiceConfig {
                name: kind.as_str().into(),
                kind: *kind,
                base_url: "http://127.0.0.1:1".into(),
                api_key: Some("fixture".into()),
                token: Some("fixture".into()),
                ..Default::default()
            })
            .collect(),
    };
    AppState {
        config: McpConfig::default(),
        auth_policy: AuthPolicy::LoopbackDev,
        service: YarrService::new(YarrClient::new(&config).unwrap(), config),
    }
}

#[test]
fn all_supported_operations_are_paginated_exactly_once() {
    let state = configured_state();
    assert_eq!(state.config.tool_mode, ToolMode::Atomic);
    let expected = catalog(&state).unwrap();
    let mut cursor = None;
    let mut names = Vec::new();
    loop {
        let (page, next) = list_page(&state, cursor.as_deref()).unwrap();
        assert!(!page.is_empty());
        assert!(page.len() <= PAGE_SIZE);
        for tool in page {
            let annotations = tool.annotations.as_ref().unwrap();
            assert!(annotations.read_only_hint.is_some());
            assert!(annotations.destructive_hint.is_some());
            assert!(annotations.open_world_hint.is_some());
            assert!(
                tool.description
                    .as_ref()
                    .is_some_and(|description| !description.trim().is_empty())
            );
            let output = tool
                .output_schema
                .as_ref()
                .expect("all discoverable tools have output schema");
            assert_eq!(output["type"], "object");
            assert!(
                output["oneOf"]
                    .as_array()
                    .is_some_and(|variants| !variants.is_empty())
            );
            assert_eq!(tool.input_schema["type"], "object");
            assert_eq!(tool.input_schema["additionalProperties"], false);
            let properties = tool.input_schema["properties"].as_object().unwrap();
            assert!(!properties.contains_key("action") || tool.name.contains("__op__"));
            names.push(tool.name.to_string());
        }
        if next.is_none() {
            break;
        }
        cursor = next;
    }
    assert_eq!(
        names,
        expected
            .iter()
            .map(|e| &e.name)
            .cloned()
            .collect::<Vec<_>>()
    );
    let generated = names.iter().filter(|name| name.contains("__op__")).count();
    assert_eq!(
        generated,
        ServiceKind::ALL
            .iter()
            .map(|kind| openapi::operations_for_kind(*kind).len())
            .sum::<usize>()
    );
    println!(
        "atomic tool count: {} total, {generated} generated, {} curated/service-status",
        names.len(),
        names.len() - generated
    );
    assert_eq!(schema_index(&state).unwrap()["toolCount"], names.len());
    assert!(names.len() > 1500);
    assert!(!names.contains(&"sonarr".to_owned()));
    assert!(!names.contains(&"yarr".to_owned()));
    assert!(!names.iter().any(|name| name.ends_with("__api_delete")));
    assert!(list_page(&state, Some("invalid-cursor")).is_err());
}

#[test]
fn atomic_identity_is_fixed_and_legacy_names_unchanged() {
    let state = configured_state();
    let (name, args) = normalize(&state, "sonarr__service_status", None).unwrap();
    assert_eq!(name, "sonarr");
    assert_eq!(args.unwrap()["action"], "service_status");
    let wrong = Map::from_iter([("action".into(), json!("api_delete"))]);
    assert!(normalize(&state, "sonarr__service_status", Some(wrong)).is_err());
    let (name, args) = normalize(&state, "sonarr__op__get_series", None).unwrap();
    assert_eq!(name, "sonarr");
    let args = args.unwrap();
    assert_eq!(args["action"], "op");
    assert_eq!(args["op"], "get_series");
    assert_eq!(args["args"], json!({}));
    assert!(normalize(&state, "sonarr__op__delete_series_by_id", None).is_err());
    let args = Map::from_iter([("action".into(), json!("service_status"))]);
    assert_eq!(
        normalize(&state, "sonarr", Some(args.clone())).unwrap(),
        ("sonarr".into(), Some(args))
    );
}

#[test]
fn component_references_are_local_and_reachable() {
    let state = configured_state();
    let entries = catalog(&state).unwrap();
    let entry = entries
        .iter()
        .find(|e| e.name == "sonarr__op__post_series")
        .unwrap();
    let schema = entry.input_schema();
    assert!(schema["properties"]["body"].is_object());
    assert!(
        schema["$defs"]
            .as_object()
            .is_some_and(|defs| !defs.is_empty())
    );
    assert!(!schema.to_string().contains("#/components/schemas/"));
}
