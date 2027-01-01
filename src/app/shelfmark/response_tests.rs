use super::*;
use serde_json::json;

#[test]
fn redaction_handles_nested_arrays() {
    let mut value = json!({"rows":[{"title":"fixture","extra":{"token":"x"},"api_key":"secret","download_url":"private"}]});
    scrub_sensitive(&mut value);
    assert_eq!(value, json!({"rows":[{"title":"fixture"}]}));
}
