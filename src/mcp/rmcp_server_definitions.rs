use super::*;
pub(super) fn schema_resource(atomic: bool) -> Resource {
    Resource::new(SCHEMA_RESOURCE_URI, "yarr service tool schema")
        .with_description(if atomic { "Atomic operation schema index; retrieve full per-tool schemas via paginated tools/list." } else { "JSON schema for the yarr MCP tool and its Code Mode parameters" })
        .with_mime_type("application/json")
}

// ── tool definition conversion ────────────────────────────────────────────────

pub(super) fn rmcp_tool_definitions_for_service(state: &AppState) -> Result<Vec<Tool>, ErrorData> {
    match state.config.tool_mode {
        // ONE tool: `yarr`. The whole fleet is reached inside a yarr script, so
        // the agent carries a single tool schema instead of one per configured
        // service.
        crate::config::ToolMode::Codemode => {
            Ok(vec![rmcp_tool_from_json(crate::mcp::schemas::yarr_tool())?])
        }
        // One tool per configured service, action-dispatched, no Code Mode
        // sandbox layer — see `ToolMode::Flat`'s doc comment for why.
        crate::config::ToolMode::Atomic => Ok(super::super::atomic::list_page(state, None)?.0),
        crate::config::ToolMode::Flat => {
            let services = state.service.configured_service_kinds();
            let mut names = std::collections::BTreeSet::new();
            if let Some((duplicate, _)) = services
                .iter()
                .find(|(name, _)| !names.insert(name.to_ascii_lowercase()))
            {
                return Err(ErrorData::internal_error(
                    format!("duplicate configured service identity: {duplicate}"),
                    None,
                ));
            }
            if let Some((reserved, _)) = services.iter().find(|(name, _)| {
                name == crate::mcp::schemas::YARR_TOOL_NAME
                    || crate::cli::router::is_infra_verb(name)
            }) {
                return Err(ErrorData::internal_error(
                    format!(
                        "configured service identity `{reserved}` is reserved; rename it before using flat MCP mode"
                    ),
                    None,
                ));
            }
            crate::mcp::schemas::tool_definitions_for_configured(&services)
                .into_iter()
                .map(rmcp_tool_from_json)
                .collect()
        }
    }
}

pub(super) fn rmcp_tool_from_json(value: Value) -> Result<Tool, ErrorData> {
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| ErrorData::internal_error("tool definition missing name", None))?;
    let description = value
        .get("description")
        .and_then(Value::as_str)
        .map(|d| Cow::Owned(d.to_string()));
    let input_schema = value
        .get("inputSchema")
        .and_then(Value::as_object)
        .cloned()
        .ok_or_else(|| ErrorData::internal_error("tool definition missing inputSchema", None))?;
    let mut tool = Tool::new_with_raw(
        Cow::Owned(name.to_string()),
        description,
        Arc::new(input_schema),
    );
    tool.output_schema = value
        .get("outputSchema")
        .and_then(Value::as_object)
        .cloned()
        .map(Arc::new);
    Ok(tool.with_icons(super::super::icons::tool_icons(name)))
}

#[cfg(test)]
pub(super) fn tool_result_from_json(value: Value) -> Result<CallToolResult, ErrorData> {
    typed_tool_result(value, &super::super::outputs::flat_schema())
}

#[cfg(test)]
pub(super) fn typed_tool_result(value: Value, schema: &Value) -> Result<CallToolResult, ErrorData> {
    typed_result_with_meta(value, schema, std::convert::identity)
}

pub(super) fn typed_result_with_meta(
    value: Value,
    schema: &Value,
    attach: impl FnOnce(CallToolResult) -> CallToolResult,
) -> Result<CallToolResult, ErrorData> {
    let (text, truncated) = token_limit::serialize_with_limit(&value);
    let structured = if truncated {
        tracing::warn!(
            bytes = text.len(),
            "MCP tool response truncated to fit token budget"
        );
        serde_json::from_str(&text)
            .map_err(|_| ErrorData::internal_error("invalid truncation marker", None))?
    } else {
        let result = serde_json::json!({"result":value});
        // The vendor may return an older/newer shape than its vendored spec.
        // Never manufacture a valid typed success or lose its actual data.
        if jsonschema::validator_for(schema).is_ok_and(|validator| validator.is_valid(&result)) {
            result
        } else {
            serde_json::json!({"schemaMismatch":true,"payloadJson":text,"reason":"Response differs from advertised schema; inspect historical JSON text or payloadJson."})
        }
    };
    let mut result = attach(CallToolResult::success(vec![ContentBlock::text(
        text.clone(),
    )]));
    result.structured_content = Some(structured);
    // Measure the serialized MCP result after attaching metadata. JSON text
    // escapes again on the wire; a fixed half-budget is not sufficient.
    let source = if truncated {
        result
            .structured_content
            .as_ref()
            .and_then(|m| m["partial"].as_str())
            .unwrap_or_default()
    } else {
        &text
    };
    let mut boundary = source.len();
    let mut partial = source.to_owned();
    while serde_json::to_vec(&result)
        .map_err(|_| ErrorData::internal_error("invalid tool response", None))?
        .len()
        > token_limit::MAX_RESPONSE_BYTES
    {
        if boundary == 0 {
            return Err(ErrorData::internal_error(
                "tool metadata exceeds response budget",
                None,
            ));
        }
        boundary = partial.floor_char_boundary(boundary / 2);
        partial.truncate(boundary);
        let marker = serde_json::json!({"truncated":true,"reason":"Response exceeds the MCP byte budget; narrow the query with fields or pagination.","partial":partial});
        result.content = vec![ContentBlock::text(marker.to_string())];
        result.structured_content = Some(marker);
    }
    Ok(result)
}

/// Whether `arguments` dispatches a destructive generated operation via the `op`
/// action (e.g. `{"action": "op", "op": "delete_series_by_id"}` against the
/// `sonarr` tool in `flat` mode). `action_is_destructive` has no notion of
/// `op`'s underlying HTTP method, so this is checked separately — otherwise a
/// generated DELETE op would dispatch through `call_tool` with no elicitation
/// prompt at all.
pub(super) fn is_destructive_op_call(state: &AppState, tool_name: &str, arguments: &Value) -> bool {
    let Some(op_name) = arguments.get("op").and_then(Value::as_str) else {
        return false;
    };
    let Ok(Some(kind)) = state.service.kind_of(tool_name) else {
        return false;
    };
    crate::openapi::find_operation(kind, op_name).is_some_and(|spec| spec.is_destructive())
}

/// Result returned when a destructive action is declined at the elicitation
/// prompt: a structured success payload (nothing was changed), not an error.
pub(super) fn declined_result(action: &str) -> Result<CallToolResult, ErrorData> {
    let value = serde_json::json!({
        "declined": true,
        "action": action,
        "note": "destructive action not confirmed; nothing was changed",
    });
    let mut result = CallToolResult::success(vec![ContentBlock::text(value.to_string())]);
    result.structured_content = Some(value);
    Ok(result)
}

pub(super) fn reject_unknown_action_before_scope(action: &str) -> Result<(), ErrorData> {
    if is_known_action(action) {
        return Ok(());
    }
    Err(ErrorData::invalid_params(
        ValidationError::UnknownAction {
            action: action.to_owned(),
        }
        .to_string(),
        None,
    ))
}

pub(super) fn effective_action(
    state: &AppState,
    tool_name: &str,
    arguments: Option<&Map<String, Value>>,
) -> Result<Option<String>, ErrorData> {
    match state.config.tool_mode {
        crate::config::ToolMode::Codemode | crate::config::ToolMode::Atomic
            if state.config.tool_mode == crate::config::ToolMode::Codemode
                || tool_name == crate::mcp::schemas::YARR_TOOL_NAME =>
        {
            if tool_name != crate::mcp::schemas::YARR_TOOL_NAME {
                return Err(ErrorData::invalid_params(
                    format!("unknown or inactive MCP tool: {tool_name}"),
                    None,
                ));
            }
            if arguments.is_some_and(|args| args.contains_key("action")) {
                return Err(ErrorData::invalid_params(
                    "the `yarr` tool does not accept `action`; its effective action is always `codemode`",
                    None,
                ));
            }
            Ok(Some("codemode".to_owned()))
        }
        crate::config::ToolMode::Flat
        | crate::config::ToolMode::Atomic
        | crate::config::ToolMode::Codemode => {
            let active = state
                .service
                .configured_service_kinds()
                .iter()
                .any(|(name, _)| name == tool_name);
            if !active {
                return Err(ErrorData::invalid_params(
                    format!("unknown or inactive MCP tool: {tool_name}"),
                    None,
                ));
            }
            match arguments.and_then(|args| args.get("action")) {
                Some(Value::String(action)) => Ok(Some(action.clone())),
                Some(_) => Err(ErrorData::invalid_params("`action` must be a string", None)),
                None => Ok(None),
            }
        }
    }
}
