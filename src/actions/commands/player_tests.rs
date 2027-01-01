use super::*;

#[test]
fn episode_selector_only_applies_to_progress() {
    let item = PLAYER_COMMANDS
        .iter()
        .find(|c| c.name == "player_item")
        .unwrap();
    let progress = PLAYER_COMMANDS
        .iter()
        .find(|c| c.name == "player_progress")
        .unwrap();
    assert!(!item.optional_params.contains(&"episode_id"));
    assert!(progress.optional_params.contains(&"episode_id"));
}
