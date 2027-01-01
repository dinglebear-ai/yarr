use super::*;
#[test]
fn download_argument_contract() {
    let args = [
        "--url",
        "https://example.org/clip",
        "--mode",
        "both",
        "--audio-format",
        "mp3",
        "--max-height",
        "720",
        "--use-archive",
    ]
    .map(str::to_owned);
    let Some(Command::Curated { action, params }) =
        parse(ServiceKind::Ytdl, "download", &args).unwrap()
    else {
        panic!("expected curated command");
    };
    assert_eq!(action, "ytdl_download");
    assert_eq!(params["max_height"], 720);
    assert_eq!(params["use_archive"], true);
    assert_eq!(params["mode"], "both");
}

#[test]
fn destination_and_missing_query_rejected() {
    assert!(
        parse(
            ServiceKind::Ytdl,
            "download",
            &["--target-path".into(), "/tmp/x".into()]
        )
        .is_err()
    );
    assert!(parse(ServiceKind::Ytdl, "search", &[]).is_err());
}
