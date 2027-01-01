use super::*;
use crate::cli::command::Command;

#[test]
fn wanted_movies_parses_pagination() {
    let args = vec![
        "--start".to_string(),
        "5".to_string(),
        "--length".to_string(),
        "10".to_string(),
    ];
    let cmd = parse(ServiceKind::Bazarr, "wanted-movies", &args)
        .unwrap()
        .unwrap();
    let Command::Curated { action, params } = cmd else {
        panic!("expected curated command");
    };
    assert_eq!(action, "subtitles_wanted_movies");
    assert_eq!(params["start"], "5");
    assert_eq!(params["length"], "10");
}

#[test]
fn providers_rejects_extra_args() {
    let args = vec!["extra".to_string()];
    assert!(parse(ServiceKind::Bazarr, "providers", &args).is_err());
}

#[test]
fn episodes_requires_one_selector_family_and_collects_ids() {
    for (flag, key) in [
        ("--series-id", "series_ids"),
        ("--episode-id", "episode_ids"),
    ] {
        let rest = [flag, "4", flag, "5"].map(String::from);
        let Command::Curated { action, params } = parse(ServiceKind::Bazarr, "episodes", &rest)
            .unwrap()
            .unwrap()
        else {
            panic!("expected curated command")
        };
        assert_eq!(action, "subtitles_episodes");
        assert_eq!(params[key], json!([4, 5]));
    }
    for args in [
        vec![],
        vec!["--start", "0"],
        vec!["--series-id", "5", "--episode-id", "4"],
    ] {
        let rest = args.into_iter().map(String::from).collect::<Vec<_>>();
        assert!(parse(ServiceKind::Bazarr, "episodes", &rest).is_err());
    }
}
