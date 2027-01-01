use super::*;

#[test]
fn progress_update_is_scoped_and_excludes_user_override() {
    let command = AUDIOBOOKSHELF_COMMANDS
        .iter()
        .find(|c| c.name == "abs_set_progress")
        .unwrap();
    assert!(command.mutates);
    assert_eq!(command.required_scope, WRITE_SCOPE);
    assert!(!command.required_params.contains(&"user_id"));
    assert!(!command.optional_params.contains(&"user_id"));
}
