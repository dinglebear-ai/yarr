//! Tests for the [`SetupCommand`] enum.

use super::*;

#[test]
fn setup_command_equality() {
    assert_eq!(SetupCommand::Check, SetupCommand::Check);
    assert_ne!(SetupCommand::Check, SetupCommand::Repair);
    assert_ne!(
        SetupCommand::PluginHook { no_repair: true },
        SetupCommand::PluginHook { no_repair: false }
    );
}

#[test]
fn setup_repair_preserves_the_selected_tool_mode() {
    use crate::config::ToolMode;

    let mut config = Config::default();
    for (mode, expected) in [
        (ToolMode::Atomic, "atomic"),
        (ToolMode::Flat, "flat"),
        (ToolMode::Codemode, "codemode"),
    ] {
        config.mcp.tool_mode = mode;
        let settings = env_settings(&config);
        let values: Vec<_> = settings
            .iter()
            .filter(|(key, _)| key == "YARR_MCP_TOOL_MODE")
            .map(|(_, value)| value.as_str())
            .collect();
        assert_eq!(values, [expected]);
    }
}
