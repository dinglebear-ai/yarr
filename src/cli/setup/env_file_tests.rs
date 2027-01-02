//! Tests for quoting and for editing an existing `.env` file.

use super::*;

#[test]
fn dotenv_assignment_leaves_safe_values_bare() {
    assert_eq!(
        dotenv_assignment("YARR_MCP_PORT", "40070").unwrap(),
        "YARR_MCP_PORT=40070"
    );
}

#[test]
fn dotenv_assignment_quotes_values_with_spaces() {
    assert_eq!(
        dotenv_assignment("KEY", "two words").unwrap(),
        "KEY=\"two words\""
    );
}

#[test]
fn dotenv_assignment_rejects_newlines() {
    assert!(dotenv_assignment("KEY", "a\nb").is_err());
}

fn merged(existing: &str, settings: &[(&str, &str)]) -> Result<String> {
    let settings: Vec<_> = settings
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    merge(Path::new(".env"), existing, &settings)
}

#[test]
fn merge_keeps_comments_and_settings_it_does_not_manage() {
    let existing = "# my notes\nRUST_LOG=debug\nYARR_MCP_ALLOWED_HOSTS=nas\n\nYARR_MCP_PORT=1\n";
    assert_eq!(
        merged(
            existing,
            &[("YARR_MCP_PORT", "2"), ("YARR_SERVICES", "plex")]
        )
        .unwrap(),
        "# my notes\nRUST_LOG=debug\nYARR_MCP_ALLOWED_HOSTS=nas\n\nYARR_MCP_PORT=2\nYARR_SERVICES=plex\n"
    );
}

#[test]
fn merge_leaves_an_up_to_date_file_exactly_as_it_was() {
    let existing = "YARR_SONARR_API_KEY=\"two words\"\n# YARR_MCP_PORT=9\nYARR_MCP_PORT=\"2\"\n";
    let settings = [("YARR_SONARR_API_KEY", "two words"), ("YARR_MCP_PORT", "2")];
    assert_eq!(merged(existing, &settings).unwrap(), existing);
}

#[test]
fn merge_replaces_a_setting_under_its_older_name() {
    assert_eq!(
        merged(
            "RUSTARR_MCP_PORT=1\nYARR_MCP_PORT=1\n",
            &[("YARR_MCP_PORT", "2")]
        )
        .unwrap(),
        "YARR_MCP_PORT=2\n"
    );
}

#[test]
fn merge_reads_back_values_with_special_characters() {
    for value in ["a$b", "a\"b", "a'b", "a\\b", "# no comment", " x "] {
        let contents = merged("", &[("YARR_MCP_TOKEN", value)]).unwrap();
        let parsed = parse_dotenv(Path::new(".env"), &contents).unwrap();
        assert_eq!(parsed["YARR_MCP_TOKEN"], value);
    }
}

#[test]
fn merge_refuses_a_file_it_cannot_read() {
    assert!(merged("not a setting\n", &[("YARR_MCP_PORT", "2")]).is_err());
}

#[cfg(unix)]
#[test]
fn save_refuses_a_symlink() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    std::fs::write(&target, "YARR_MCP_PORT=1\n").unwrap();
    std::os::unix::fs::symlink(&target, dir.path().join(".env")).unwrap();
    assert!(save(dir.path(), &[("YARR_MCP_PORT".into(), "2".into())]).is_err());
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "YARR_MCP_PORT=1\n"
    );
}

#[test]
fn bearer_replaces_a_saved_mode_but_is_not_added() {
    let settings = [("YARR_MCP_AUTH_MODE".to_owned(), "bearer".to_owned())];
    let path = Path::new(".env");
    assert_eq!(
        merge(
            path,
            "YARR_MCP_AUTH_MODE=oauth\nRUST_LOG=debug\n",
            &settings
        )
        .unwrap(),
        "YARR_MCP_AUTH_MODE=bearer\nRUST_LOG=debug\n"
    );
    assert_eq!(
        merge(path, "RUST_LOG=debug\n", &settings).unwrap(),
        "RUST_LOG=debug\n"
    );
}
