use super::*;
use crate::openapi::find_operation;

// Every output variant is an MCP object and every generated operation's
// vendored references compile as JSON Schema, including recursive types.
#[test]
fn all_generated_result_schemas_compile() {
    for kind in ServiceKind::ALL {
        for op in openapi::operations_for_kind(kind) {
            let schema = operation_schema(kind, op);
            assert_eq!(schema["type"], "object");
            let validator = jsonschema::validator_for(&schema)
                .unwrap_or_else(|error| panic!("{} {}: {error}", kind.as_str(), op.name));
            for fixture in [
                json!({"truncated":true,"reason":"cap","partial":"[]"}),
                json!({"declined":true,"action":"op","note":"nothing changed"}),
                json!({"error":{"class":"fixture","reason":"fixture","hint":"fixture"}}),
                json!({"schemaMismatch":true,"payloadJson":"{}","reason":"schema drift"}),
            ] {
                assert!(
                    validator.is_valid(&fixture),
                    "{} {}: {fixture}",
                    kind.as_str(),
                    op.name
                );
            }
            assert!(!validator.is_valid(&json!({})));
        }
    }
}

#[test]
fn generated_array_object_and_binary_contracts_are_real_types() {
    let op = find_operation(ServiceKind::Sonarr, "get_series").unwrap();
    let schema = operation_schema(ServiceKind::Sonarr, op);
    let validator = jsonschema::validator_for(&schema).unwrap();
    assert!(validator.is_valid(&json!({"result":[{"title":"demo","airTime":null}]})));
    assert!(!validator.is_valid(&json!({"result":[{"title":123}]})));
    assert!(!validator.is_valid(&json!({"result":{"unexpected":"field"}})));
    assert!(validator.is_valid(&json!({"result":{"ok":true,"status":204}})));
    assert!(validator.is_valid(&json!({"result":{"status":200,"mediaType":"image/jpeg","contentDisposition":null,"base64":"AA=="}})));
}

#[test]
fn action_and_codemode_outputs_are_object_contracts() {
    let schema = codemode_schema();
    let validator = jsonschema::validator_for(&schema).unwrap();
    assert!(
        validator.is_valid(&json!({"result":{"result":[1],"calls":[],"logs":[],"artifacts":[]}}))
    );
    assert!(!validator.is_valid(&json!({"result":{"result":1}})));
    let schema = action_schema(ServiceKind::Plex, "player_libraries");
    let validator = jsonschema::validator_for(&schema).unwrap();
    assert!(validator.is_valid(&json!({"result":{"service":"plex","kind":"plex","libraries":[{"id":"1","title":"TV","type":"show"}]}})));
    assert!(!validator.is_valid(
        &json!({"result":{"service":"plex","kind":"plex","libraries":[{"title":"TV"}]}})
    ));
    for kind in ServiceKind::ALL {
        for action in crate::actions::valid_actions_for_kind(kind) {
            let schema = action_schema(kind, action);
            jsonschema::validator_for(&schema)
                .unwrap_or_else(|e| panic!("{} {action}: {e}", kind.as_str()));
        }
    }
}
