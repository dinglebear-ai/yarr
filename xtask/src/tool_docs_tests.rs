use super::*;

#[test]
fn generated_reference_lists_every_curated_action() {
    let document = render();
    for command in curated_commands() {
        assert!(
            document.contains(&format!("| `{}` |", command.name)),
            "missing generated row for {}",
            command.name
        );
    }
    assert!(document.contains("## Bazarr Subtitle Actions"));
    assert!(document.contains("## Tracearr Actions"));
    assert!(document.contains("## Shelfmark Actions"));
    assert!(document.contains("## MeTube Actions"));
    assert!(document.contains("## Audiobookshelf Actions"));
    assert!(!document.contains("MISSING ENDPOINT MAPPING"));
    assert!(!document.contains("## GenericOnly Services"));
    assert!(document.contains("last_reviewed: \"2026-07-16\""));
}

#[test]
fn generated_reference_lists_exact_supported_kinds_for_every_action() {
    let document = render();
    for command in curated_commands() {
        let expected = ServiceKind::ALL
            .iter()
            .copied()
            .filter(|kind| yarr::action_allowed_for_kind(command.name, *kind))
            .map(|kind| kind.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        assert!(
            document.contains(&format!("| `{}` | {} |", command.name, expected)),
            "wrong supported kinds for {}",
            command.name
        );
    }
}
