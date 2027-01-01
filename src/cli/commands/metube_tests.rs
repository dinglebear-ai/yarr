use super::*;
#[test]
fn enqueue_parses_typed_flags() {
    let flags = [
        "--url",
        "https://youtu.be/abc123",
        "--download-type",
        "video",
        "--format",
        "mp4",
        "--quality",
        "720",
        "--pending",
    ]
    .map(str::to_owned);
    let Some(Command::Curated { action, params }) =
        parse(ServiceKind::Metube, "enqueue", &flags).unwrap()
    else {
        panic!("expected curated command")
    };
    assert_eq!(action, "metube_add");
    assert_eq!(params["pending"], true);
    assert_eq!(params["quality"], "720");
}
#[test]
fn rejects_arbitrary_options() {
    assert!(
        parse(
            ServiceKind::Metube,
            "enqueue",
            &["--folder".into(), "/tmp".into()]
        )
        .is_err()
    );
    assert!(parse(ServiceKind::Metube, "cancel", &[]).is_err());
}
