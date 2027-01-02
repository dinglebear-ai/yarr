//! Tests for the settings that Yarr hands to the sign-in library.

use super::*;

#[test]
fn sign_in_limits_reach_the_sign_in_library() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::default();
    let auth = &mut config.mcp.auth;
    auth.public_url = Some("https://yarr.example.com".into());
    auth.google_client_id = Some("id".into());
    auth.google_client_secret = Some("secret".into());
    auth.admin_email = "you@example.com".into();
    auth.sqlite_path = dir.path().join("auth.db").display().to_string();
    auth.key_path = dir.path().join("auth-jwt.pem").display().to_string();
    auth.register_rpm = 7;
    auth.authorize_rpm = 11;

    let built = oauth_config(&config, &"ab".repeat(32)).unwrap();

    assert_eq!(built.register_requests_per_minute, 7);
    assert_eq!(built.authorize_requests_per_minute, 11);
}
