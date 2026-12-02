//! Window-manager rules that tell a tiling window manager to leave wayward alone.
//!
//! wayward registers the bar as an AppBar and marks its windows
//! `WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`. GlazeWM and komorebi already skip
//! windows with those extended styles, so these rules are a belt-and-braces
//! guarantee: even if a WM changes its filtering, it cannot tile the bar or the
//! AI popup.

/// Targets accepted by `--wm-rules`.
pub const TARGETS: [&str; 2] = ["glazewm", "komorebi"];

const GLAZEWM: &str = r#"# GlazeWM (~/.glzr/glazewm/config.yaml). Merge into the top-level
# `window_rules:` list instead of pasting a second `window_rules:` key.
window_rules:
  - commands: ["ignore"]
    match:
      - window_process: { equals: "wayward" }
"#;

const KOMOREBI: &str = r#"// komorebi (komorebi.json). Merge into the existing "ignore_rules" array.
"ignore_rules": [
  { "kind": "Exe", "id": "wayward.exe" }
]
"#;

/// Snippet for one window manager, or `None` for an unknown target.
pub fn rules_for(target: &str) -> Option<&'static str> {
    match target.to_ascii_lowercase().as_str() {
        "glazewm" => Some(GLAZEWM),
        "komorebi" => Some(KOMOREBI),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glazewm_rule_ignores_wayward_process() {
        let rules = rules_for("glazewm").expect("glazewm is a supported target");
        assert!(rules.contains("window_process"));
        assert!(rules.contains("wayward"));
        assert!(rules.contains("ignore"));
    }

    #[test]
    fn komorebi_rule_ignores_wayward_exe() {
        let rules = rules_for("komorebi").expect("komorebi is a supported target");
        assert!(rules.contains("ignore_rules"));
        assert!(rules.contains("wayward.exe"));
    }

    #[test]
    fn target_lookup_is_case_insensitive() {
        assert_eq!(rules_for("GlazeWM"), rules_for("glazewm"));
    }

    #[test]
    fn unknown_target_has_no_rules() {
        assert!(rules_for("i3").is_none());
    }

    #[test]
    fn supported_targets_all_resolve() {
        for target in TARGETS {
            assert!(rules_for(target).is_some(), "{target} must resolve");
        }
    }
}
