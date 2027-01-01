use super::*;

#[test]
fn admin_requests_parse_without_identity_or_arbitrary_payload() {
    assert!(
        parse(
            ServiceKind::Shelfmark,
            "admin-requests",
            &["--limit".into(), "10".into()]
        )
        .unwrap()
        .is_some()
    );
    assert!(
        parse(
            ServiceKind::Shelfmark,
            "approve-request",
            &[
                "--request-id".into(),
                "1".into(),
                "--user-id".into(),
                "2".into()
            ]
        )
        .is_err()
    );
}
