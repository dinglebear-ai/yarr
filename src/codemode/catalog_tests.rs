//! Discovery catalog tests.

use super::*;
use crate::config::ServiceKind;

fn services() -> Vec<(String, ServiceKind)> {
    vec![
        ("sonarr".to_string(), ServiceKind::Sonarr),
        ("radarr".to_string(), ServiceKind::Radarr),
        ("plex".to_string(), ServiceKind::Plex),
    ]
}

#[test]
fn catalog_paths_are_fully_qualified_per_service() {
    let cat = build_catalog(&services());
    let paths: Vec<&str> = cat.iter().map(CatalogEntry::path).collect();
    // Spec-backed services expose their generated operations (+ service_status),
    // each prefixed with the service name. The service is baked into the path.
    assert!(paths.contains(&"sonarr.service_status"));
    assert!(paths.contains(&"radarr.service_status"));
    assert!(paths.contains(&"sonarr.get_series"));
    assert!(paths.contains(&"radarr.get_movie"));
    assert!(paths.contains(&"sonarr.delete_series_by_id"));
    // No bare action names leak in — discovery only offers callable paths.
    assert!(!paths.contains(&"get_series"));
    assert!(!paths.contains(&"integrations"));
    assert!(!paths.contains(&"codemode"));
}

#[test]
fn each_entry_carries_its_service() {
    let cat = build_catalog(&services());
    let series = cat
        .iter()
        .find(|e| e.path() == "sonarr.get_series")
        .unwrap();
    assert_eq!(series.service(), Some("sonarr"));
    assert_eq!(series.method(), "get_series");
    assert_eq!(series.kind(), "operation");
    // Capability carries the OpenAPI tag, not "infra".
    assert_ne!(series.capability_label(), "infra");
    assert!(!series.description().is_empty());
    // `service` is baked in, never a param the script passes.
    assert!(!series.required_params().contains(&"service"));
    // A DELETE op is flagged destructive (metadata only — Code Mode dispatches
    // it immediately, same as any other action).
    let del = cat
        .iter()
        .find(|e| e.path() == "sonarr.delete_series_by_id")
        .unwrap();
    assert!(del.destructive());
}

#[test]
fn catalog_paths_are_unique() {
    let cat = build_catalog(&services());
    let mut paths: Vec<&str> = cat.iter().map(CatalogEntry::path).collect();
    paths.sort_unstable();
    let mut deduped = paths.clone();
    deduped.dedup();
    assert_eq!(paths, deduped, "catalog callable paths must be unique");
}

#[test]
fn raw_api_client_is_documented_service_agnostically() {
    let cat = build_catalog(&services());
    let get = cat
        .iter()
        .find(|e| e.path() == "api.<service>.get")
        .unwrap();
    assert_eq!(get.scope().as_str(), "write"); // api_get requires write scope
    assert!(!get.destructive());
    assert!(get.service().is_none(), "raw-api docs are service-agnostic");

    let del = cat
        .iter()
        .find(|e| e.path() == "api.<service>.delete")
        .unwrap();
    assert!(del.destructive(), "api_delete is destructive");
}

#[test]
fn catalog_json_is_valid_json_array() {
    let json = catalog_json(&services());
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(parsed.is_array());
    assert!(
        parsed
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry.get("kind").and_then(|k| k.as_str()) == Some("operation"))
    );
    assert_eq!(
        parsed.as_array().unwrap().len(),
        build_catalog(&services()).len()
    );
}

#[test]
fn empty_services_yields_only_raw_api_docs() {
    let cat = build_catalog(&[]);
    // No services configured → only the four service-agnostic raw-API entries.
    assert_eq!(cat.len(), 4);
    assert!(cat.iter().all(|e| e.service().is_none()));
}

#[test]
fn sab_history_is_not_a_qbit_callable() {
    assert!(super::service_action_names(ServiceKind::Sabnzbd).contains(&"download_history"));
    assert!(!super::service_action_names(ServiceKind::Qbittorrent).contains(&"download_history"));
}

#[test]
fn requests_services_advertise_only_their_own_operations() {
    let catalog = build_catalog(&[
        ("legacy".into(), ServiceKind::Overseerr),
        ("requests".into(), ServiceKind::Seerr),
    ]);
    let paths: Vec<_> = catalog.iter().map(CatalogEntry::path).collect();
    assert!(paths.contains(&"legacy.get_request"));
    assert!(paths.contains(&"requests.get_request"));
    assert!(paths.contains(&"requests.get_settings_plex_library"));
    assert!(!paths.contains(&"legacy.get_settings_plex_library"));
    assert!(paths.contains(&"legacy.get_settings_notifications_lunasea"));
    assert!(!paths.contains(&"requests.get_settings_notifications_lunasea"));
    assert!(catalog.iter().any(|entry| {
        entry.path().starts_with("requests.delete_blocklist_") && entry.destructive()
    }));
}

#[test]
fn metube_shared_callables_do_not_hide_native_or_expose_unsupported_actions() {
    let paths = service_action_names(ServiceKind::Metube);
    assert!(paths.contains(&"download_queue"));
    assert!(paths.contains(&"download_remove"));
    assert!(paths.contains(&"metube_history"));
    assert!(paths.contains(&"metube_clear"));
    assert!(!paths.contains(&"download_pause"));
    assert!(!paths.contains(&"download_history"));
}

#[test]
fn portable_player_actions_preserve_native_and_exact_supported_matrix() {
    let cat = build_catalog(&[
        ("plex".to_string(), ServiceKind::Plex),
        ("jelly".to_string(), ServiceKind::Jellyfin),
        ("books".to_string(), ServiceKind::Audiobookshelf),
        ("silo".to_string(), ServiceKind::Silo),
        ("arr".to_string(), ServiceKind::Sonarr),
    ]);
    let paths = cat.iter().map(CatalogEntry::path).collect::<Vec<_>>();
    assert!(paths.contains(&"plex.get_sections"));
    assert!(paths.contains(&"plex.player_libraries"));
    assert!(!paths.contains(&"plex.player_set_progress"));
    assert!(paths.contains(&"jelly.player_set_progress"));
    assert!(paths.contains(&"books.player_set_progress"));
    assert!(paths.contains(&"books.abs_set_progress"));
    assert!(paths.contains(&"silo.player_libraries"));
    assert!(paths.contains(&"silo.player_progress"));
    assert!(paths.contains(&"silo.get_items"));
    assert!(!paths.contains(&"silo.player_set_progress"));
    assert!(!paths.contains(&"arr.player_libraries"));
}
