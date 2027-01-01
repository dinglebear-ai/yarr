use super::paging_query;

#[test]
fn paging_query_omits_absent_values_and_stringifies_present_values() {
    assert!(paging_query(None, None).is_empty());
    assert_eq!(
        paging_query(Some(10), Some(25)),
        vec![("start", "10".to_string()), ("length", "25".to_string())]
    );
}

#[test]
fn episodes_query_uses_repeated_bracketed_sonarr_ids() {
    use super::{ServiceConfig, build_operation_url, episode_query};
    let config = ServiceConfig {
        base_url: "http://localhost:6767/base".into(),
        ..ServiceConfig::default()
    };
    for (series, episodes, expected) in [
        (vec![2, 5], vec![], "seriesid%5B%5D=2&seriesid%5B%5D=5"),
        (vec![], vec![4, 8], "episodeid%5B%5D=4&episodeid%5B%5D=8"),
    ] {
        let query = episode_query(&series, &episodes).unwrap();
        let url = build_operation_url(&config, "/api/episodes", &[], &query).unwrap();
        assert_eq!(url.path(), "/base/api/episodes");
        assert_eq!(url.query(), Some(expected));
    }
    for (series, episodes) in [
        (vec![], vec![]),
        (vec![1], vec![2]),
        (vec![0], vec![]),
        (vec![], vec![-1]),
    ] {
        assert!(episode_query(&series, &episodes).is_err());
    }
}

#[tokio::test]
async fn episode_action_dispatches_sonarr_ids_and_rejects_pagination_only() {
    use crate::actions::{YarrAction, execute_service_action};
    use crate::config::{ServiceConfig, ServiceKind, YarrConfig};
    use crate::yarr::YarrClient;
    use axum::{Json, Router, extract::RawQuery, routing::get};
    use serde_json::json;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let config = YarrConfig {
        services: vec![ServiceConfig {
            kind: ServiceKind::Bazarr,
            name: "bazarr".into(),
            api_key: Some("test".into()),
            base_url: format!("http://{}", listener.local_addr().unwrap()),
            ..ServiceConfig::default()
        }],
    };
    let svc = super::YarrService::new(YarrClient::new(&config).unwrap(), config);
    let router = Router::new().route(
        "/api/episodes",
        get(|RawQuery(query): RawQuery| async move { Json(json!({"query":query})) }),
    );
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let action = YarrAction::from_mcp_args(
        &json!({"service":"bazarr","action":"subtitles_episodes","episode_ids":[3,4]}),
    )
    .unwrap();
    let result = execute_service_action(&svc, &action).await.unwrap();
    assert_eq!(result["query"], "episodeid%5B%5D=3&episodeid%5B%5D=4");
    let missing =
        YarrAction::from_mcp_args(&json!({"service":"bazarr","action":"subtitles_episodes"}))
            .unwrap();
    assert!(
        execute_service_action(&svc, &missing)
            .await
            .unwrap_err()
            .to_string()
            .contains("series_ids")
    );
    server.abort();
}
