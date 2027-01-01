use super::*;

#[test]
fn kind_queries_include_infra_and_only_matching_curated_actions() {
    let sonarr = valid_actions_for_kind(ServiceKind::Sonarr);
    assert!(sonarr.contains(&"help"));
    assert!(sonarr.contains(&"op"));
    assert!(!sonarr.contains(&"download_queue"));
    assert!(action_allowed_for_kind("help", ServiceKind::Sonarr));
    assert!(!action_allowed_for_kind(
        "download_queue",
        ServiceKind::Sonarr
    ));
}

#[test]
fn curated_parameter_queries_are_consistent() {
    assert!(curated_param_names().contains(&"service"));
    for action in actions_for_curated_param("service") {
        assert!(
            required_params_for_action(action).contains(&"service")
                || curated_command(action)
                    .is_some_and(|command| command.optional_params.contains(&"service"))
        );
    }
}

#[test]
fn sab_history_is_not_exposed_to_torrent_clients() {
    assert_eq!(
        allowed_kind_names_for_action("download_history"),
        vec!["sabnzbd"]
    );
    for (kind, allowed) in [
        (ServiceKind::Sabnzbd, true),
        (ServiceKind::Qbittorrent, false),
    ] {
        assert_eq!(action_allowed_for_kind("download_history", kind), allowed);
        assert_eq!(
            valid_actions_for_kind(kind).contains(&"download_history"),
            allowed
        );
    }
}

#[test]
fn metube_common_actions_share_scope_without_advertising_unsupported_pause_or_sab_history() {
    for action in [
        "download_queue",
        "download_add",
        "download_resume",
        "download_remove",
        "metube_clear",
        "metube_history",
    ] {
        assert!(
            action_allowed_for_kind(action, ServiceKind::Metube),
            "{action}"
        );
        assert!(valid_actions_for_kind(ServiceKind::Metube).contains(&action));
        assert!(allowed_kind_names_for_action(action).contains(&"metube"));
    }
    for action in [
        "download_pause",
        "download_history",
        "api_delete",
        "api_get",
    ] {
        assert!(
            !action_allowed_for_kind(action, ServiceKind::Metube),
            "{action}"
        );
        assert!(!valid_actions_for_kind(ServiceKind::Metube).contains(&action));
        assert!(!allowed_kind_names_for_action(action).contains(&"metube"));
    }
    assert!(action_is_destructive("download_remove"));
    assert!(action_is_destructive("metube_clear"));
}
