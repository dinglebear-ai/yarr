use super::*;

#[test]
fn exact_state_rejects_missing_or_ambiguous_snapshot() {
    assert_eq!(
        state(&json!({"queue":[],"pending":[{"id":"p"}],"done":[]}), "p").unwrap(),
        ItemState::Pending
    );
    assert!(
        state(
            &json!({"queue":[{"id":"x"}],"pending":[{"id":"x"}],"done":[]}),
            "x"
        )
        .is_err()
    );
    assert!(state(&json!({"queue":[{"id":"x"}],"pending":[]}), "x").is_err());
    assert!(state(&json!({"queue":[],"pending":[],"done":[]}), "x").is_err());
    assert!(validate_id("all").is_err());
    assert!(
        state(
            &json!({"queue":["malformed"],"pending":[{"id":"p"}],"done":[]}),
            "p"
        )
        .is_err()
    );
}
