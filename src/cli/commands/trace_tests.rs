use super::*;
use crate::cli::command::Command;

#[test]
fn terminate_stream_parses_id_and_reason() {
    let args = vec![
        "--id".to_string(),
        "stream-1".to_string(),
        "--reason".to_string(),
        "maintenance".to_string(),
    ];
    let cmd = parse(ServiceKind::Tracearr, "terminate-stream", &args)
        .unwrap()
        .unwrap();
    let Command::Curated { action, params } = cmd else {
        panic!("expected curated command");
    };
    assert_eq!(action, "trace_terminate_stream");
    assert_eq!(params["id"], "stream-1");
    assert_eq!(params["reason"], "maintenance");
}

#[test]
fn streams_summary_flag_maps_to_boolean_param() {
    let args = vec!["--summary".to_string()];
    let cmd = parse(ServiceKind::Tracearr, "streams", &args)
        .unwrap()
        .unwrap();
    let Command::Curated { action, params } = cmd else {
        panic!("expected curated command");
    };
    assert_eq!(action, "trace_streams");
    assert_eq!(params["summary"], true);
}

#[test]
fn trace_v2_uses_typed_arguments_without_mixing_v1_page_numbers() {
    let parse_args = |verb, flags: &[&str]| {
        parse(
            ServiceKind::Tracearr,
            verb,
            &flags.iter().map(|x| x.to_string()).collect::<Vec<_>>(),
        )
    };
    let Some(Command::Curated { action, params }) =
        parse_args("v2-history", &["--watched", "false", "--page-size", "20"]).unwrap()
    else {
        panic!("expected command")
    };
    assert_eq!(action, "trace_v2_history");
    assert_eq!(params["watched"], false);
    assert_eq!(params["page_size"], 20);
    assert!(parse_args("v2-history", &["--page", "2"]).is_err());
    assert!(parse_args("v2-user", &[]).is_err());
    assert!(parse_args("v2-top-media", &["--media-type", "show", "--days", "abc"]).is_err());
}
