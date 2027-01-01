use super::*;
#[test]
fn typed_progress_and_episode() {
    let args = [
        "--id",
        "item-1",
        "--episode-id",
        "episode-1",
        "--position-seconds",
        "42",
        "--duration-seconds",
        "120",
    ]
    .map(str::to_owned);
    let Some(Command::Curated { action, params }) =
        parse(ServiceKind::Audiobookshelf, "set-progress", &args).unwrap()
    else {
        panic!("expected command")
    };
    assert_eq!(action, "abs_set_progress");
    assert_eq!(params["position_seconds"], 42);
    assert_eq!(params["episode_id"], "episode-1");
}
#[test]
fn cannot_select_another_user() {
    assert!(
        parse(
            ServiceKind::Audiobookshelf,
            "progress",
            &["--user-id".into(), "other".into()]
        )
        .is_err()
    );
    assert!(parse(ServiceKind::Audiobookshelf, "search", &[]).is_err());
}
