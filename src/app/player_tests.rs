use super::*;
#[test]
fn supported_provider_matrix_and_unknown_progress() {
    assert!(supports_player(ServiceKind::Plex));
    assert!(supports_player(ServiceKind::Jellyfin));
    assert!(supports_player(ServiceKind::Audiobookshelf));
    assert!(!supports_player(ServiceKind::Sonarr));
    assert!(!supports_player_action(
        ServiceKind::Plex,
        "player_set_progress"
    ));
    assert_eq!(
        progress_from_item("plex", &json!({"duration":10000})),
        json!({"duration_seconds":10.0,"position_seconds":null,"finished":null})
    );
    assert_eq!(
        progress_from_item(
            "silo",
            &json!({"RunTimeTicks":90_000_000,"UserData":{"PlaybackPositionTicks":20_000_000,"Played":false}})
        ),
        json!({"duration_seconds":9.0,"position_seconds":2.0,"finished":false})
    );
    assert_eq!(
        abs_progress(&json!({"currentTime":1.5,"duration":20.0,"isFinished":false}))["position_seconds"],
        1.5
    );
}
#[test]
fn search_and_item_shapes_are_strict() {
    let hub = json!({"MediaContainer":{"Hub":[{"Metadata":[{"ratingKey":99,"librarySectionID":9,"title":"Wrong"},{"ratingKey":12,"librarySectionID":1,"title":"A","type":"movie"},{"ratingKey":100,"title":"Unknown"}]}]}});
    let rows = plex_search(&hub, "1").unwrap();
    assert_eq!(item("plex", &rows[0]).unwrap()["id"], "12");
    assert!(item("plex", &json!({"title":"missing id"})).is_err());
    assert!(
        plex_metadata(
            &json!({"MediaContainer":{"Metadata":[{"ratingKey":"12"}]}}),
            "13"
        )
        .is_err()
    );
}
#[tokio::test]
async fn jellyfin_current_account_and_normalized_progress_request() {
    use crate::{
        config::{ServiceConfig, YarrConfig},
        yarr::YarrClient,
    };
    use axum::{
        Json, Router,
        extract::Query,
        routing::{get, post},
    };
    use std::collections::HashMap;
    let router=Router::new().route("/Users/Me",get(||async{Json(json!({"Id":"user-1","Token":"PRIVATE"}))}))
 .route("/UserViews",get(|Query(q):Query<HashMap<String,String>>|async move{assert_eq!(q["userId"],"user-1");Json(json!({"Items":[{"Id":"lib-1","Name":"Movies","CollectionType":"movies"}]}))}))
 .route("/Items",get(|Query(q):Query<HashMap<String,String>>|async move{assert_eq!(q["searchTerm"],"foo&limit=999");assert_eq!(q["limit"],"5");assert_eq!(q["parentId"],"lib-1");assert_eq!(q["userId"],"user-1");Json(json!({"Items":[{"Id":"item-1","Name":"Movie","Type":"Movie","RunTimeTicks":1000000000}]}))}))
 .route("/Items/item-1",get(|Query(q):Query<HashMap<String,String>>|async move{assert_eq!(q["userId"],"user-1");Json(json!({"Id":"item-1","Name":"Movie","Type":"Movie","RunTimeTicks":1000000000,"UserData":{"PlaybackPositionTicks":200000000,"Played":false}}))}))
 .route("/UserItems/item-1/UserData",post(|Query(q):Query<HashMap<String,String>>,Json(body):Json<Value>|async move{assert_eq!(q["userId"],"user-1");assert_eq!(body,json!({"PlaybackPositionTicks":500000000,"PlayedPercentage":50.0}));Json(json!({"PlaybackPositionTicks":500000000,"Played":false}))}));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let cfg = YarrConfig {
        services: vec![ServiceConfig {
            name: "video".into(),
            kind: ServiceKind::Jellyfin,
            base_url: format!("http://{addr}"),
            token: Some("fixture".into()),
            ..Default::default()
        }],
    };
    let svc = YarrService::new(YarrClient::new(&cfg).unwrap(), cfg);
    assert_eq!(
        svc.player_libraries("video").await.unwrap()["libraries"][0]["id"],
        "lib-1"
    );
    assert_eq!(
        svc.player_search("video", "lib-1", "foo&limit=999", Some(5))
            .await
            .unwrap()["items"][0]["id"],
        "item-1"
    );
    assert_eq!(
        svc.player_progress("video", "item-1", None).await.unwrap()["progress"]["position_seconds"],
        20.0
    );
    assert_eq!(
        svc.player_set_progress("video", "item-1", None, 50, 100)
            .await
            .unwrap()["progress"]["position_seconds"],
        50.0
    );
    assert!(
        svc.player_set_progress("video", "item-1", None, 50, 90)
            .await
            .is_err()
    );
    task.abort();
}

#[tokio::test]
async fn plex_routes_and_audiobookshelf_normalization() {
    use crate::{
        config::{ServiceConfig, YarrConfig},
        yarr::YarrClient,
    };
    use axum::{Json, Router, extract::Query, routing::get};
    use std::collections::HashMap;
    let router=Router::new()
 .route("/library/sections/all",get(|Query(q):Query<HashMap<String,String>>|async move{assert_eq!(q["X-Plex-Token"],"fixture");Json(json!({"MediaContainer":{"Directory":[{"key":"1","title":"Movies","type":"movie"}]}}))}))
 .route("/hubs/search",get(|Query(q):Query<HashMap<String,String>>|async move{assert_eq!(q["sectionId"],"1");assert_eq!(q["query"],"query");Json(json!({"MediaContainer":{"Hub":[{"Metadata":[{"ratingKey":"wrong","librarySectionID":"9","title":"Wrong"},{"ratingKey":"2","librarySectionID":"1","title":"A","type":"movie"}]}]}}))}))
 .route("/library/metadata/2",get(||async{Json(json!({"MediaContainer":{"Metadata":[{"ratingKey":"2","title":"A","type":"movie","duration":10000,"viewOffset":2500,"viewCount":0}]}}))}))
 .route("/api/libraries",get(||async{Json(json!({"libraries":[{"id":"lib1","name":"Books","mediaType":"book"}]}))}))
 .route("/api/libraries/lib1/search",get(||async{Json(json!({"book":[{"libraryItem":{"id":"book1","mediaType":"book","media":{"metadata":{"title":"Book"},"duration":90}}}]}))}))
 .route("/api/items/book1",get(||async{Json(json!({"id":"book1","mediaType":"book","media":{"metadata":{"title":"Book"},"duration":90}}))}))
 .route("/api/me/progress/book1",get(||async{Json(json!({"duration":90,"currentTime":45,"isFinished":false}))}));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let cfg = YarrConfig {
        services: vec![
            ServiceConfig {
                name: "plex".into(),
                kind: ServiceKind::Plex,
                base_url: format!("http://{addr}"),
                token: Some("fixture".into()),
                ..Default::default()
            },
            ServiceConfig {
                name: "abs".into(),
                kind: ServiceKind::Audiobookshelf,
                base_url: format!("http://{addr}"),
                token: Some("fixture".into()),
                ..Default::default()
            },
        ],
    };
    let svc = YarrService::new(YarrClient::new(&cfg).unwrap(), cfg);
    assert_eq!(
        svc.player_libraries("plex").await.unwrap()["libraries"][0]["id"],
        "1"
    );
    assert_eq!(
        svc.player_search("plex", "1", "query", Some(1))
            .await
            .unwrap()["items"][0]["id"],
        "2"
    );
    assert_eq!(
        svc.player_progress("plex", "2", None).await.unwrap()["progress"]["position_seconds"],
        2.5
    );
    assert!(
        svc.player_set_progress("plex", "2", None, 5, 10)
            .await
            .is_err()
    );
    assert_eq!(
        svc.player_libraries("abs").await.unwrap()["libraries"][0]["title"],
        "Books"
    );
    assert_eq!(
        svc.player_search("abs", "lib1", "Book", None)
            .await
            .unwrap()["items"][0]["title"],
        "Book"
    );
    assert_eq!(
        svc.player_item("abs", "book1", None).await.unwrap()["item"]["duration_seconds"],
        90.0
    );
    assert_eq!(
        svc.player_progress("abs", "book1", None).await.unwrap()["progress"]["position_seconds"],
        45.0
    );
    task.abort();
}
