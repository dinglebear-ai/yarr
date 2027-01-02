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
