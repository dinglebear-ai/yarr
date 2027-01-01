use super::*;

#[test]
fn destructive_commands_require_write_scope() {
    let deletes: Vec<_> = METUBE_COMMANDS
        .iter()
        .filter(|cmd| cmd.destructive)
        .collect();
    assert!(!deletes.is_empty());
    assert!(
        deletes
            .iter()
            .all(|cmd| cmd.required_scope == WRITE_SCOPE && cmd.mutates)
    );
}
