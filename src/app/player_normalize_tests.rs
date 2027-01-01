use super::*;

#[test]
fn normalizes_units_and_rejects_missing_identity() {
    assert_eq!(
        item(
            "plex",
            &json!({"ratingKey":"1","title":"fixture","duration":120000})
        )
        .unwrap()["duration_seconds"],
        120.0
    );
    assert!(item("plex", &json!({"title":"fixture"})).is_err());
    assert_eq!(
        jellyfin_duration(&json!({"RunTimeTicks":10000000})),
        Some(1.0)
    );
}
