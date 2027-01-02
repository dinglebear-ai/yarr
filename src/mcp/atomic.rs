//! Per-operation MCP catalog. Tool identity fixes the operation and service:
//! the client's arguments cannot replace either.

use std::{collections::BTreeSet, sync::Arc};

use rmcp::{
    ErrorData,
    model::{Tool, ToolAnnotations},
};
use serde_json::{Map, Value, json};

use crate::{
    actions::{action_spec, curated_command, valid_actions_for_kind},
    config::ServiceKind,
    openapi::{self, BodyEncoding, OperationSpec},
    server::AppState,
};

use super::schemas;

const PAGE_SIZE: usize = 100;
const PAGE_BYTES: usize = 512 * 1024;

#[derive(Clone, Copy)]
enum Operation {
    Action(&'static str),
    Generated(&'static OperationSpec),
}

struct Entry {
    name: String,
    service: String,
    kind: ServiceKind,
    operation: Operation,
}

fn catalog(state: &AppState) -> Result<Vec<Entry>, ErrorData> {
    let services = state.service.configured_service_kinds();
    let service_names = services
        .iter()
        .map(|(name, _)| name.to_ascii_lowercase())
        .collect::<BTreeSet<_>>();
    if service_names.len() != services.len()
        || service_names.contains("yarr")
        || service_names
            .iter()
            .any(|name| crate::cli::router::is_infra_verb(name))
    {
        return Err(ErrorData::internal_error(
            "duplicate or reserved configured service identity",
            None,
        ));
    }
    let mut names = BTreeSet::new();
    let mut entries = Vec::new();
    for (service, kind) in &services {
        for action in valid_actions_for_kind(*kind) {
            // Passthrough and nested scripting stay callable only through legacy
            // service tools; the atomic catalog does not advertise catch-alls.
            if curated_command(action).is_none() && !matches!(action, "service_status") {
                continue;
            }
            entries.push(Entry {
                name: format!("{service}__{action}"),
                service: service.clone(),
                kind: *kind,
                operation: Operation::Action(action),
            });
        }
        for op in openapi::operations_for_kind(*kind) {
            entries.push(Entry {
                name: format!("{service}__op__{}", op.name),
                service: service.clone(),
                kind: *kind,
                operation: Operation::Generated(op),
            });
        }
    }
    for entry in &entries {
        if service_names.contains(&entry.name.to_ascii_lowercase())
            || !names.insert(entry.name.to_ascii_lowercase())
        {
            return Err(ErrorData::internal_error(
                format!("ambiguous atomic MCP tool name: {}", entry.name),
                None,
            ));
        }
        if entry.name.len() > 128
            || !entry
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        {
            return Err(ErrorData::internal_error(
                format!("invalid atomic MCP tool name: {}", entry.name),
                None,
            ));
        }
    }
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(entries)
}

/// The schema resource is a compact index, not a truncated list of tools.
pub(super) fn schema_index(state: &AppState) -> Result<Value, ErrorData> {
    Ok(json!({
        "mode": "atomic",
        "toolCount": catalog(state)?.len(),
        "discovery": "tools/list",
        "pagination": "Follow nextCursor until absent; every item contains its full inputSchema.",
        "namePattern": ["<service>__<action>", "<service>__op__<operation>"],
    }))
}

pub(super) fn list_page(
    state: &AppState,
    cursor: Option<&str>,
) -> Result<(Vec<Tool>, Option<String>), ErrorData> {
    let entries = catalog(state)?;
    let start = match cursor {
        None => 0,
        Some(cursor) => {
            entries
                .binary_search_by(|entry| entry.name.as_str().cmp(cursor))
                .map_err(|_| ErrorData::invalid_params("invalid atomic tools cursor", None))?
                + 1
        }
    };
    let mut tools = Vec::new();
    let mut bytes = 0usize;
    for entry in entries.iter().skip(start).take(PAGE_SIZE) {
        let tool = entry.definition();
        let size = serde_json::to_vec(&tool)
            .map_err(|_| ErrorData::internal_error("cannot serialize atomic MCP tool", None))?
            .len();
        // Never truncate a schema, even when an individual tool exceeds the
        // target page size. Stop before adding a second oversized entry.
        if !tools.is_empty() && bytes.saturating_add(size) > PAGE_BYTES {
            break;
        }
        bytes = bytes.saturating_add(size);
        tools.push(tool);
    }
    let end = start + tools.len();
    let next = (end < entries.len()).then(|| entries[end - 1].name.clone());
    Ok((tools, next))
}

/// Translate an atomic name into a canonical service-tool call before the
/// existing scope, destructive-confirmation and execution dispatch.
pub(super) fn normalize(
    state: &AppState,
    name: &str,
    arguments: Option<Map<String, Value>>,
) -> Result<(String, Option<Map<String, Value>>), ErrorData> {
    let entries = catalog(state)?;
    let Some(entry) = entries.into_iter().find(|entry| entry.name == name) else {
        // Deliberate hidden compatibility, still checked by effective_action.
        return Ok((name.to_owned(), arguments));
    };
    let input = arguments.unwrap_or_default();
    let schema = entry.input_schema();
    let props = schema["properties"]
        .as_object()
        .expect("generated object schema");
    if let Some(key) = input.keys().find(|key| !props.contains_key(*key)) {
        return Err(ErrorData::invalid_params(
            format!("unknown parameter for {name}: {key}"),
            None,
        ));
    }
    if let Some(missing) = schema["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .find(|key| input.get(*key).is_none_or(Value::is_null))
    {
        return Err(ErrorData::invalid_params(
            format!("missing required parameter for {name}: {missing}"),
            None,
        ));
    }
    let result = match entry.operation {
        Operation::Action(action) => {
            let mut input = input;
            input.insert("action".into(), json!(action));
            input
        }
        Operation::Generated(op) => Map::from_iter([
            ("action".into(), json!("op")),
            ("op".into(), json!(op.name)),
            ("args".into(), Value::Object(input)),
        ]),
    };
    Ok((entry.service, Some(result)))
}

impl Entry {
    fn definition(&self) -> Tool {
        let (description, read, destructive) = match self.operation {
            Operation::Action(action) => {
                if let Some(cmd) = curated_command(action) {
                    (cmd.description, !cmd.mutates, cmd.destructive)
                } else {
                    let spec = action_spec(action).expect("registered action");
                    (spec.description, !spec.mutates, spec.destructive)
                }
            }
            Operation::Generated(op) => (op.summary, op.is_read(), op.is_destructive()),
        };
        // The destructive hint is conservative for all non-additive writes.
        let mut tool = Tool::new_with_raw(
            self.name.clone(),
            Some(
                match self.operation {
                    Operation::Generated(op) => format!(
                        "{} ({}): {} {} — {description}",
                        self.service,
                        self.kind.as_str(),
                        op.method.as_str(),
                        op.path
                    ),
                    Operation::Action(_) => {
                        format!("{} ({}): {description}", self.service, self.kind.as_str())
                    }
                }
                .into(),
            ),
            Arc::new(
                self.input_schema()
                    .as_object()
                    .expect("object schema")
                    .clone(),
            ),
        )
        .with_annotations(ToolAnnotations::from_raw(
            None,
            Some(read),
            Some(destructive || !read),
            Some(read),
            Some(true),
        ));
        tool.output_schema = Some(Arc::new(
            match self.operation {
                Operation::Action(action) => super::outputs::action_schema(self.kind, action),
                Operation::Generated(op) => super::outputs::operation_schema(self.kind, op),
            }
            .as_object()
            .expect("object output schema")
            .clone(),
        ));
        tool
    }

    fn input_schema(&self) -> Value {
        match self.operation {
            Operation::Action(action) => schemas::atomic_action_schema(self.kind, action),
            Operation::Generated(op) => generated_schema(self.kind, op),
        }
    }
}

fn generated_schema(kind: ServiceKind, op: &OperationSpec) -> Value {
    let mut properties = Map::new();
    let mut required = Vec::new();
    let mut definitions = Map::new();
    for parameter in op.parameters {
        let mut value = fragment(parameter.schema);
        resolve_refs(kind, &mut value, &mut definitions);
        properties.insert(parameter.name.into(), value);
        if parameter.required {
            required.push(parameter.name);
        }
    }
    if !op.responses.is_empty() {
        let media = op
            .responses
            .iter()
            .map(|r| r.media_type)
            .collect::<BTreeSet<_>>();
        properties.insert(
            "responseContentType".into(),
            json!({"type":"string","enum":media}),
        );
    }
    let mut body_required = Vec::new();
    if let Some(body) = op.request_body {
        let mut alternatives = Vec::new();
        for repr in body.representations {
            match repr.encoding {
                BodyEncoding::Binary => {
                    body_required.push("bodyBase64");
                    properties.insert(
                        "bodyBase64".into(),
                        json!({"type":"string", "contentEncoding":"base64"}),
                    );
                }
                BodyEncoding::Multipart => {
                    // Multipart can use structured body plus an optional file.
                    body_required.extend(["body", "multipartFileBase64"]);
                    properties.insert(
                        "multipartFileBase64".into(),
                        json!({"type":"string","contentEncoding":"base64"}),
                    );
                    properties.insert("fileName".into(), json!({"type":"string"}));
                    let mut schema = fragment(repr.schema);
                    resolve_refs(kind, &mut schema, &mut definitions);
                    alternatives.push(schema);
                }
                _ => {
                    body_required.push("body");
                    let mut schema = fragment(repr.schema);
                    resolve_refs(kind, &mut schema, &mut definitions);
                    alternatives.push(schema);
                }
            }
        }
        if !alternatives.is_empty() {
            let schema = if alternatives.len() == 1 {
                alternatives.remove(0)
            } else {
                json!({"anyOf":alternatives})
            };
            properties.insert("body".into(), schema);
        }
        properties.insert("contentType".into(), json!({"type":"string","enum": body.representations.iter().map(|r| r.media_type).collect::<BTreeSet<_>>() }));
        if !body.required {
            body_required.clear();
        }
    }
    body_required.sort_unstable();
    body_required.dedup();
    let mut result = json!({"type":"object","properties":properties,"required":required,"additionalProperties":false});
    if body_required.len() == 1 {
        result["required"]
            .as_array_mut()
            .expect("required array")
            .push(json!(body_required[0]));
    } else if !body_required.is_empty() {
        result["anyOf"] = json!(
            body_required
                .iter()
                .map(|arg| json!({"required":[arg]}))
                .collect::<Vec<_>>()
        );
    }
    if !definitions.is_empty() {
        result["$defs"] = Value::Object(definitions);
    }
    result
}

pub(super) fn fragment(raw: &str) -> Value {
    match serde_json::from_str(raw) {
        Ok(value @ Value::Object(_)) | Ok(value @ Value::Bool(_)) => value,
        _ => json!({}),
    }
}

/// Rewrite OpenAPI component references to reachable local JSON Schema defs.
/// Seed a definition before recursion so recursive schemas terminate.
pub(super) fn resolve_refs(
    kind: ServiceKind,
    value: &mut Value,
    definitions: &mut Map<String, Value>,
) {
    match value {
        Value::Object(object) => {
            if let Some(reference) = object
                .get("$ref")
                .and_then(Value::as_str)
                .and_then(|value| value.strip_prefix("#/components/schemas/"))
                .map(str::to_owned)
            {
                if !definitions.contains_key(&reference)
                    && let Some(component) = openapi::types_for_kind(kind)
                        .iter()
                        .find(|ty| ty.name == reference)
                {
                    definitions.insert(reference.clone(), json!({}));
                    let mut schema = fragment(component.schema);
                    resolve_refs(kind, &mut schema, definitions);
                    definitions.insert(reference.clone(), schema);
                }
                object.insert("$ref".into(), json!(format!("#/$defs/{reference}")));
            }
            for child in object.values_mut() {
                resolve_refs(kind, child, definitions);
            }
            if object.get("nullable").and_then(Value::as_bool) == Some(true) {
                object.remove("nullable");
                let inner = Value::Object(std::mem::take(object));
                *value = json!({"anyOf":[inner,{"type":"null"}]});
            }
        }
        Value::Array(array) => {
            for child in array {
                resolve_refs(kind, child, definitions);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
#[path = "atomic_tests.rs"]
mod tests;
