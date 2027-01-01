//! Derived action-registry queries and action-to-service-kind validation.

use crate::{capability::Capability, config::ServiceKind};

use super::{ParamType, action_names, action_spec, curated_command, curated_commands};

pub fn curated_command_names() -> Vec<&'static str> {
    curated_commands().iter().map(|cmd| cmd.name).collect()
}

pub fn all_action_names() -> Vec<&'static str> {
    let mut names = action_names();
    names.extend(curated_command_names());
    names
}

pub fn curated_param_names() -> Vec<&'static str> {
    let mut params = Vec::new();
    for command in curated_commands() {
        for param in command
            .required_params
            .iter()
            .chain(command.optional_params)
        {
            if !params.contains(param) {
                params.push(*param);
            }
        }
    }
    params
}

pub fn curated_param_type(param: &str) -> Option<ParamType> {
    curated_commands()
        .iter()
        .flat_map(|command| command.typed_params)
        .find_map(|(name, kind)| (*name == param).then_some(*kind))
}

pub fn actions_for_curated_param(param: &str) -> Vec<&'static str> {
    curated_commands()
        .iter()
        .filter(|command| {
            command.required_params.contains(&param) || command.optional_params.contains(&param)
        })
        .map(|command| command.name)
        .collect()
}

pub fn required_params_for_action(action: &str) -> Vec<&'static str> {
    if let Some(command) = curated_command(action) {
        return command.required_params.to_vec();
    }
    action_spec(action)
        .map(|spec| spec.required_params.to_vec())
        .unwrap_or_default()
}

pub fn action_is_destructive(action: &str) -> bool {
    action_spec(action)
        .map(|spec| spec.destructive)
        .or_else(|| curated_command(action).map(|command| command.destructive))
        .unwrap_or(false)
}

fn is_infra_action(action: &str) -> bool {
    action_spec(action).is_some()
}

#[allow(dead_code)]
pub fn allowed_kind_names_for_action(action: &str) -> Vec<&'static str> {
    if is_infra_action(action) {
        return ServiceKind::ALL
            .iter()
            .filter(|kind| action_allowed_for_kind(action, **kind))
            .map(|kind| kind.as_str())
            .collect();
    }
    curated_command(action).map_or_else(Vec::new, |command| {
        ServiceKind::ALL
            .iter()
            .filter(|kind| command.supports_kind(**kind))
            .map(|kind| kind.as_str())
            .collect()
    })
}

pub fn capability_digest() -> Option<String> {
    const ORDER: &[(Capability, &str)] = &[
        (Capability::ArrManager, "arr"),
        (Capability::Indexer, "indexer"),
        (Capability::DownloadClient, "download_client"),
        (Capability::MediaServer, "media_server"),
        (Capability::Requests, "requests"),
        (Capability::Stats, "stats"),
        (Capability::Shelfmark, "shelfmark"),
        (Capability::Metube, "metube"),
        (Capability::Audiobookshelf, "audiobookshelf"),
    ];

    let segments = ORDER
        .iter()
        .filter_map(|(capability, label)| {
            let commands = curated_commands()
                .iter()
                .filter(|command| command.capability == *capability)
                .map(|command| {
                    let kinds = allowed_kind_names_for_action(command.name);
                    let capability_kinds = ServiceKind::ALL
                        .iter()
                        .filter(|kind| kind.supports_capability(*capability))
                        .count();
                    if kinds.len() < capability_kinds {
                        format!("{} ({} only)", command.name, kinds.join(", "))
                    } else {
                        command.name.to_string()
                    }
                })
                .collect::<Vec<_>>();
            if commands.is_empty() {
                return None;
            }
            let kinds = ServiceKind::ALL
                .iter()
                .filter(|kind| kind.supports_capability(*capability))
                .map(|kind| kind.as_str())
                .collect::<Vec<_>>();
            Some(format!(
                "{label}({}): {}",
                kinds.join(","),
                commands.join(",")
            ))
        })
        .collect::<Vec<_>>();
    (!segments.is_empty()).then(|| segments.join(" | "))
}

impl super::CommandDescriptor {
    /// Complete per-kind availability for validation, schemas, CLI help and Code Mode.
    pub fn supports_kind(&self, kind: ServiceKind) -> bool {
        kind.supports_capability(self.capability)
            && (self.name != "download_history" || kind == ServiceKind::Sabnzbd)
            && !(self.name == "download_pause" && kind == ServiceKind::Metube)
    }
}

pub fn action_allowed_for_kind(action: &str, kind: ServiceKind) -> bool {
    if matches!(kind, ServiceKind::Metube | ServiceKind::Audiobookshelf)
        && matches!(
            action,
            "api_get" | "api_post" | "api_put" | "api_delete" | "op"
        )
    {
        return false;
    }
    is_infra_action(action)
        || curated_command(action).is_some_and(|command| command.supports_kind(kind))
}

pub fn valid_actions_for_kind(kind: ServiceKind) -> Vec<&'static str> {
    let mut names = action_names();
    names.retain(|action| action_allowed_for_kind(action, kind));
    names.extend(
        curated_commands()
            .iter()
            .filter(|command| command.supports_kind(kind))
            .map(|command| command.name),
    );
    names
}

#[cfg(test)]
#[path = "registry_queries_tests.rs"]
mod tests;
