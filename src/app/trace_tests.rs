use super::{optional_query, paging_query};

#[test]
fn optional_query_omits_empty_values() {
    assert!(optional_query("period", None).is_empty());
    assert!(optional_query("period", Some("")).is_empty());
    assert_eq!(
        optional_query("period", Some("week")),
        vec![("period", "week".to_string())]
    );
}

#[test]
fn paging_query_uses_tracearr_page_size_wire_name() {
    assert_eq!(
        paging_query(Some(2), Some(50)),
        vec![("page", "2".to_string()), ("pageSize", "50".to_string())]
    );
}

#[tokio::test]
async fn trace_v2_records_all_bounded_data_routes_and_keeps_opaque_cursors() {
    use crate::actions::curated_command;
    use crate::config::{ServiceConfig, ServiceKind, YarrConfig};
    use crate::yarr::YarrClient;
    use axum::{
        Json, Router,
        http::{HeaderMap, Uri},
        routing::get,
    };
    use serde_json::json;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let router = Router::new().fallback(get(|uri: Uri, headers: HeaderMap| async move {
        assert_eq!(headers["authorization"], "Bearer test-only");
        Json(json!({"path":uri.path(),"query":uri.query(),"meta":{"nextCursor":"a+b=/&"}}))
    }));
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let config = YarrConfig {
        services: vec![ServiceConfig {
            name: "tracearr".into(),
            kind: ServiceKind::Tracearr,
            base_url: format!("http://{address}/base"),
            token: Some("test-only".into()),
            ..ServiceConfig::default()
        }],
    };
    let svc = super::YarrService::new(YarrClient::new(&config).unwrap(), config);
    let id = "12d4c018-354b-4269-9060-57cf4ce3c012";
    for (verb, path) in [
        ("servers", "servers"),
        ("libraries", "libraries"),
        ("streams", "streams"),
        ("violations", "violations"),
        ("violation", "violations/{id}"),
        ("users", "users"),
        ("user", "users/{id}"),
        ("user_stats", "users/{id}/stats"),
        ("user_history", "users/{id}/history"),
        ("media", "media/{ref}"),
        ("media_children", "media/{ref}/children"),
        ("media_stats", "media/{ref}/stats"),
        ("media_history", "media/{ref}/history"),
        ("media_watchers", "media/{ref}/watchers"),
        ("history", "history"),
        ("recently_added", "recently-added"),
        ("watched_media", "watched-media"),
        ("top_media", "top-media"),
    ] {
        let cmd = curated_command(&format!("trace_v2_{verb}")).unwrap();
        let mut args = json!({"service":"tracearr"});
        if path.contains("{ref}") {
            args["ref"] = json!("movie:tmdb:584");
        }
        if path.contains("{id}") {
            args["id"] = json!(id);
        }
        if cmd.required_params.contains(&"media_type") {
            args["media_type"] = json!("movie");
        }
        if cmd.optional_params.contains(&"cursor") {
            args["cursor"] = json!("a+b=/&");
            args["page_size"] = json!(33);
        }
        if verb == "history" {
            args["watched"] = json!(false);
        }
        let data = (cmd.handler)(&svc, &args).await.unwrap();
        assert_eq!(
            data["path"],
            format!(
                "/base/api/v2/public/{}",
                path.replace("{ref}", "movie:tmdb:584").replace("{id}", id)
            )
        );
        assert_eq!(data["meta"]["nextCursor"], "a+b=/&");
        if cmd.optional_params.contains(&"cursor") {
            let query = data["query"].as_str().unwrap();
            assert!(query.contains("cursor=a%2Bb%3D%2F%26"));
            assert!(query.contains("pageSize=33"));
            if verb == "history" {
                assert!(query.contains("watched=false"));
            }
        }
    }
}

#[test]
fn trace_v2_rejects_invalid_filters_and_path_segments() {
    use crate::actions::curated_command;
    use crate::config::ServiceConfig;
    use serde_json::json;
    let svc = ServiceConfig {
        base_url: "http://localhost:1234".into(),
        ..ServiceConfig::default()
    };
    for (verb, path, args) in [
        ("user", "/users/{id}", json!({"id":"a/b"})),
        ("media", "/media/{ref}", json!({"ref":"movie:tmdb:1/../2"})),
        ("history", "/history", json!({"page_size":101})),
        ("history", "/history", json!({"page":1})),
        ("history", "/history", json!({"watched":"false"})),
        ("top_media", "/top-media", json!({"media_type":"episode"})),
        (
            "top_media",
            "/top-media",
            json!({"media_type":"show","days":366}),
        ),
    ] {
        let cmd = curated_command(&format!("trace_v2_{verb}")).unwrap();
        assert!(super::trace_v2_url(&svc, &args, path, cmd.typed_params).is_err());
    }
}
