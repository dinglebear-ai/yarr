use super::*;
#[test]
fn common_player_rejects_unsupported_write() {
    let args = [
        "--id",
        "42",
        "--position-seconds",
        "5",
        "--duration-seconds",
        "10",
    ]
    .map(str::to_owned);
    assert!(parse(ServiceKind::Plex, "player-set-progress", &args).is_err());
    assert!(parse(ServiceKind::Jellyfin, "player-set-progress", &args).is_ok());
    assert!(parse(ServiceKind::Audiobookshelf, "player-set-progress", &args).is_ok());
    assert!(parse(ServiceKind::Sonarr, "player-libraries", &[]).is_err());
}
