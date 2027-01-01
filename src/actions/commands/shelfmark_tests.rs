use super::*;

#[test]
fn admin_request_command_requires_privileged_scope_and_reject_confirmation() {
    let list = SHELFMARK_COMMANDS
        .iter()
        .find(|c| c.name == "shelfmark_admin_requests")
        .unwrap();
    assert_eq!(list.required_scope, WRITE_SCOPE);
    assert!(!list.mutates);
    let reject = SHELFMARK_COMMANDS
        .iter()
        .find(|c| c.name == "shelfmark_reject_request")
        .unwrap();
    assert!(reject.mutates && reject.destructive);
}
