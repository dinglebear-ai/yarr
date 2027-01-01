//! Runtime tests for the generated-operation registry + scalar rendering.

use super::*;
use serde_json::{Value, json};

#[test]
fn scalar_rendering_covers_string_number_bool_only() {
    assert_eq!(scalar_to_string(&json!("x")).as_deref(), Some("x"));
    assert_eq!(scalar_to_string(&json!(42)).as_deref(), Some("42"));
    assert_eq!(scalar_to_string(&json!(true)).as_deref(), Some("true"));
    // Non-scalars are rejected so we never send `[object Object]`.
    assert!(scalar_to_string(&json!({"a": 1})).is_none());
    assert!(scalar_to_string(&json!([1, 2])).is_none());
    assert!(scalar_to_string(&json!(null)).is_none());
}

#[test]
fn find_operation_resolves_known_and_rejects_unknown() {
    // Sonarr is generated; a known op resolves and an unknown one does not.
    assert!(find_operation(ServiceKind::Sonarr, "get_system_status").is_some());
    assert!(find_operation(ServiceKind::Sonarr, "nope_not_real").is_none());
    // A doc-based kind has no generated operations.
    assert!(operations_for_kind(ServiceKind::Tautulli).is_empty());
    assert!(!is_generated(ServiceKind::Tautulli));
}

#[test]
fn generated_registry_exposes_explicit_omission_markers() {
    for kind in [
        ServiceKind::Sonarr,
        ServiceKind::Radarr,
        ServiceKind::Prowlarr,
        ServiceKind::Overseerr,
        ServiceKind::Seerr,
        ServiceKind::Jellyfin,
        ServiceKind::Silo,
        ServiceKind::Plex,
    ] {
        for omitted in omitted_operations_for_kind(kind) {
            assert!(!omitted.name.is_empty());
            assert!(!omitted.path.is_empty());
            assert!(!omitted.reason.is_empty());
            assert!(find_operation(kind, omitted.name).is_none());
        }
    }
}

/// Table-invariant guard over EVERY generated operation across all 7 spec-backed
/// kinds. This enforces, at test time, the contracts the `OperationSpec` doc
/// comments describe but the (generated-data) types don't structurally guarantee —
/// so a regeneration that emits a bad method, a path/param mismatch, or a dangling
/// type reference fails CI instead of surfacing at request time.
#[test]
fn every_generated_operation_is_well_formed() {
    const KINDS: &[ServiceKind] = &[
        ServiceKind::Sonarr,
        ServiceKind::Radarr,
        ServiceKind::Prowlarr,
        ServiceKind::Overseerr,
        ServiceKind::Seerr,
        ServiceKind::Jellyfin,
        ServiceKind::Silo,
        ServiceKind::Plex,
    ];
    for &kind in KINDS {
        let ops = operations_for_kind(kind);
        assert!(
            !ops.is_empty(),
            "{} should have generated ops",
            kind.as_str()
        );
        let type_names: std::collections::HashSet<&str> =
            types_for_kind(kind).iter().map(|t| t.name).collect();
        let mut seen = std::collections::HashSet::new();

        for op in ops {
            let where_ = format!("{}.{}", kind.as_str(), op.name);
            // 1. method is structurally typed and renders to the upstream verb.
            assert!(
                !op.method.as_str().is_empty(),
                "{where_}: method must render"
            );
            // 2. op names are unique per kind (callable dispatch keys).
            assert!(seen.insert(op.name), "{where_}: duplicate op name");
            // 3. Parameter metadata is complete and path placeholders match the
            // declared path parameters in both directions.
            for parameter in op.parameters {
                assert!(!parameter.name.is_empty(), "{where_}: unnamed parameter");
                serde_json::from_str::<Value>(parameter.schema).unwrap_or_else(|error| {
                    panic!("{where_}.{}: invalid schema JSON: {error}", parameter.name)
                });
                if parameter.location == ParameterLocation::Path {
                    assert!(parameter.required, "{where_}: path params are required");
                }
            }
            //    Placeholders may be whole-segment (`/{id}/`) OR embedded
            //    (`stream.{container}`), so scan for every `{name}` substring — the
            //    same way build_operation_url substitutes them.
            let mut placeholders: Vec<&str> = Vec::new();
            let mut rest = op.path;
            while let Some(open) = rest.find('{') {
                let after = &rest[open + 1..];
                let close = after.find('}').expect("balanced braces in generated path");
                placeholders.push(&after[..close]);
                rest = &after[close + 1..];
            }
            for ph in &placeholders {
                assert!(
                    op.parameters
                        .iter()
                        .any(|parameter| parameter.location == ParameterLocation::Path
                            && parameter.name == *ph),
                    "{where_}: path placeholder {{{ph}}} not in parameters"
                );
            }
            for pp in op
                .parameters
                .iter()
                .filter(|parameter| parameter.location == ParameterLocation::Path)
            {
                assert!(
                    placeholders.contains(&pp.name),
                    "{where_}: path parameter `{}` has no matching placeholder",
                    pp.name
                );
            }
            // 4. request/response type references resolve within the kind's TYPES.
            for ty in [op.request_type, op.response_type].into_iter().flatten() {
                assert!(
                    type_names.contains(ty),
                    "{where_}: type `{ty}` not found in generated TYPES"
                );
            }
            if let Some(body) = op.request_body {
                assert!(!body.representations.is_empty());
            }
            for representation in op
                .request_body
                .into_iter()
                .flat_map(|body| body.representations)
                .chain(op.responses.iter())
            {
                assert!(!representation.media_type.is_empty());
                serde_json::from_str::<Value>(representation.schema).unwrap_or_else(|error| {
                    panic!("{where_}: invalid representation schema JSON: {error}")
                });
                serde_json::from_str::<Value>(representation.encoding_metadata).unwrap_or_else(
                    |error| panic!("{where_}: invalid encoding metadata JSON: {error}"),
                );
            }
        }
    }
}

#[test]
fn servarr_browser_identity_flows_are_not_generated_callables() {
    for kind in [ServiceKind::Sonarr, ServiceKind::Radarr] {
        for path in [
            "/login/sso",
            "/loggedout",
            "/logout/backchannel",
            "/reset-password",
            "/reset-password/request",
        ] {
            if kind == ServiceKind::Radarr && path.starts_with("/reset-password") {
                continue;
            }
            assert!(operations_for_kind(kind).iter().all(|op| op.path != path));
            assert!(
                omitted_operations_for_kind(kind)
                    .iter()
                    .any(|op| op.path == path)
            );
        }
        assert!(find_operation(kind, "get_login").is_some());
    }
}

#[test]
fn sonarr_v5_bulk_preview_and_lookup_preserve_v4_operations() {
    let kind = ServiceKind::Sonarr;
    let preview = find_operation(kind, "get_rename_bulk").unwrap();
    assert_eq!(preview.path, "/api/v3/rename/bulk");
    assert_eq!(preview.method.as_str(), "GET");
    assert_eq!(preview.query_params, &["seriesIds"]);
    assert_eq!(
        find_operation(kind, "get_rename").unwrap().path,
        "/api/v3/rename"
    );
    let lookup = find_operation(kind, "get_series_lookup").unwrap();
    assert!(
        lookup
            .parameters
            .iter()
            .any(|p| p.name == "language" && !p.required)
    );
}

#[test]
fn seerr_and_overseerr_have_distinct_operation_catalogs() {
    use ServiceKind::{Overseerr, Seerr};

    assert_eq!(operations_for_kind(Seerr).len(), 217);
    assert!(omitted_operations_for_kind(Seerr).is_empty());
    assert!(!types_for_kind(Seerr).is_empty());
    for kind in [Overseerr, Seerr] {
        let requests = find_operation(kind, "get_request").unwrap();
        assert_eq!(requests.path, "/api/v1/request");
        assert_eq!(requests.query_params.contains(&"mediaType"), kind == Seerr);
        assert_eq!(
            requests.query_params.contains(&"sortDirection"),
            kind == Seerr
        );
        assert_eq!(
            find_operation(kind, "get_settings_plex_library").is_some(),
            kind == Seerr
        );
        assert_eq!(
            find_operation(kind, "get_settings_notifications_lunasea").is_some(),
            kind == Overseerr
        );
        let season = operations_for_kind(kind)
            .iter()
            .find(|op| op.path.starts_with("/api/v1/tv/{tvId}/season/"))
            .unwrap();
        assert!(season.path_params.contains(if kind == Seerr {
            &"seasonNumber"
        } else {
            &"seasonId"
        }));
    }
}

#[test]
fn silo_exposes_only_the_audited_compatibility_reads() {
    let operations = operations_for_kind(ServiceKind::Silo);
    assert_eq!(operations.len(), 12);
    assert!(operations.iter().all(|op| op.method.is_read()));
    for (name, path) in [
        ("get_items", "/Items"),
        ("get_item", "/Items/{id}"),
        ("get_latest_media", "/Items/Latest"),
        ("get_next_up", "/Shows/NextUp"),
        ("get_resume_items", "/UserItems/Resume"),
        ("get_sessions", "/Sessions"),
    ] {
        let op = find_operation(ServiceKind::Silo, name).unwrap();
        assert_eq!(op.path, path);
        assert!(!op.responses.is_empty());
    }
    assert!(find_operation(ServiceKind::Silo, "get_users").is_none());
    assert!(find_operation(ServiceKind::Jellyfin, "get_users").is_some());
}

#[test]
fn plex_local_targets_keep_the_intended_methods_and_subtitle_correction() {
    for (name, method, path) in [
        (
            "search_subtitles",
            HttpMethod::Get,
            "/library/metadata/{ids}/subtitles",
        ),
        (
            "download_subtitles",
            HttpMethod::Put,
            "/library/metadata/{ids}/subtitles",
        ),
        (
            "list_sonically_similar",
            HttpMethod::Get,
            "/library/metadata/{ids}/nearest",
        ),
        (
            "delete_collection_item",
            HttpMethod::Put,
            "/library/collections/{collectionId}/items/{itemId}",
        ),
        (
            "get_nearest_metadata",
            HttpMethod::Get,
            "/library/metadata/{id}/nearest",
        ),
        (
            "discover_devices",
            HttpMethod::Get,
            "/media/grabbers/devices/discover",
        ),
        (
            "empty_trash",
            HttpMethod::Put,
            "/library/sections/{sectionId}/emptyTrash",
        ),
        (
            "refresh_section",
            HttpMethod::Post,
            "/library/sections/{sectionId}/refresh",
        ),
    ] {
        let op = find_operation(ServiceKind::Plex, name).unwrap();
        assert_eq!(op.method, method);
        assert_eq!(op.path, path);
    }
    let ops = operations_for_kind(ServiceKind::Plex);
    for path in [
        "/users",
        "/pins",
        "/resources",
        "/auth/token",
        "/webhooks",
        "/home/users",
        "/library/search",
        "/myplex/claim",
    ] {
        assert!(!ops.iter().any(|op| op.path == path));
    }
    assert!(
        !ops.iter()
            .any(|op| op.method == HttpMethod::Get && op.path.ends_with("/emptyTrash"))
    );
}

#[test]
fn plex_effects_distinguish_method_from_action() {
    let plex = |name| find_operation(ServiceKind::Plex, name).unwrap();
    for name in [
        "discover_devices",
        "transcode_music",
        "start_transcode_session",
    ] {
        assert_eq!(plex(name).method, HttpMethod::Get);
        assert!(!plex(name).is_read());
        assert!(!plex(name).is_destructive());
    }
    for name in [
        "empty_trash",
        "delete_collection_item",
        "delete_metadata_item",
    ] {
        assert!(!plex(name).is_read());
        assert!(plex(name).is_destructive());
    }
    assert!(plex("search_subtitles").is_read());
    assert!(!plex("download_subtitles").is_destructive());
    for kind in [
        ServiceKind::Jellyfin,
        ServiceKind::Sonarr,
        ServiceKind::Radarr,
        ServiceKind::Overseerr,
        ServiceKind::Prowlarr,
    ] {
        for op in operations_for_kind(kind) {
            assert_eq!(op.is_read(), op.method.is_read());
            assert_eq!(op.is_destructive(), op.method.is_delete());
        }
    }
}
