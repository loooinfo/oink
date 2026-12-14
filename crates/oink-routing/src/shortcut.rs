//! Local shortcut rules and focus-independent, one-shot action requests.
use crate::{Chord, Mods, Os};
pub use oink_foundation::shortcut::NativeShortcutAction;
use oink_foundation::{input::KeyCode, session::Boot};
use serde::{Deserialize, Serialize};

pub const CAPABILITY: &str = "oink.input.scoped-shortcuts/1";
pub const ACTION_PREFIX: &str = "scoped_shortcut:";
pub const MAX_BINDINGS: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutScope {
    Current,
    #[default]
    All,
    Selected,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ShortcutAction {
    ShowDesktop,
    LockScreen,
    Custom {
        #[serde(default)]
        windows: Vec<String>,
        #[serde(default)]
        macos: Vec<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopedShortcut {
    pub id: String,
    pub name: String,
    pub keys: Vec<String>,
    pub enabled: bool,
    #[serde(default)]
    pub scope: ShortcutScope,
    #[serde(default = "include_self")]
    pub include_self: bool,
    #[serde(default)]
    pub devices: Vec<String>,
    #[serde(deserialize_with = "migrate_action")]
    pub action: ShortcutAction,
}
fn migrate_action<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<ShortcutAction, D::Error> {
    Ok(ShortcutAction::deserialize(deserializer)?.into_custom())
}
fn include_self() -> bool {
    true
}

pub fn chord_keys(names: &[String]) -> Result<Vec<KeyCode>, String> {
    let chord = Chord::parse(names).map_err(|e| e.to_string())?;
    if chord.key.page() != 7 {
        return Err("Shortcut actions require a keyboard key".into());
    }
    let mut keys = Vec::new();
    for (modifier, key) in [
        (Mods::CTRL, KeyCode::LEFT_CTRL),
        (Mods::ALT, KeyCode::LEFT_ALT),
        (Mods::SHIFT, KeyCode::LEFT_SHIFT),
        (Mods::META, KeyCode::LEFT_GUI),
    ] {
        if chord.mods.contains(modifier) {
            keys.push(key);
        }
    }
    keys.push(chord.key);
    Ok(keys)
}

impl ShortcutAction {
    /// Retain old rule identities, triggers and targets while making their keys editable.
    pub fn into_custom(self) -> Self {
        match self {
            Self::ShowDesktop => Self::Custom {
                windows: vec!["Meta".into(), "D".into()],
                macos: vec!["F11".into()],
            },
            Self::LockScreen => Self::Custom {
                windows: vec!["Meta".into(), "L".into()],
                macos: vec!["Ctrl".into(), "Meta".into(), "Q".into()],
            },
            custom => custom,
        }
    }
    pub fn native(&self, os: Os) -> Option<NativeShortcutAction> {
        if !matches!(os, Os::Windows | Os::MacOS) {
            return None;
        }
        match self {
            Self::ShowDesktop => Some(NativeShortcutAction::ShowDesktop),
            Self::LockScreen => Some(NativeShortcutAction::LockScreen),
            Self::Custom { windows, macos } => {
                let names = if os == Os::Windows { windows } else { macos };
                chord_keys(names).ok().map(NativeShortcutAction::Keys)
            }
        }
    }
}

pub fn defaults() -> Vec<ScopedShortcut> {
    vec![ScopedShortcut {
        id: "show-desktop".into(),
        name: "显示桌面".into(),
        keys: vec!["Ctrl".into(), "Alt".into(), "Shift".into(), "D".into()],
        enabled: false,
        scope: ShortcutScope::All,
        include_self: true,
        devices: Vec::new(),
        action: ShortcutAction::ShowDesktop.into_custom(),
    }]
}

pub fn validate(bindings: &[ScopedShortcut]) -> Result<(), String> {
    if bindings.len() > MAX_BINDINGS {
        return Err("Too many shortcut actions".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    let mut chords = Vec::new();
    for binding in bindings {
        if binding.id.is_empty()
            || binding.id.len() > 96
            || !ids.insert(&binding.id)
            || binding.name.trim().is_empty()
            || binding.name.len() > 256
            || binding.devices.len() > 16
        {
            return Err("Invalid shortcut action identity or targets".into());
        }
        if binding.scope == ShortcutScope::Selected && binding.devices.is_empty() {
            return Err("Select at least one shortcut target".into());
        }
        if binding
            .devices
            .iter()
            .any(|id| id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            return Err("Invalid shortcut target device".into());
        }
        if !binding.keys.is_empty() {
            chord_keys(&binding.keys)?;
            let chord = Chord::parse(&binding.keys).map_err(|e| e.to_string())?;
            if chords.contains(&chord) {
                return Err("Shortcut triggers must be distinct".into());
            }
            chords.push(chord);
        } else if binding.enabled {
            return Err("Enabled shortcut actions need a trigger".into());
        }
        if let ShortcutAction::Custom { windows, macos } = &binding.action {
            if windows.is_empty() && macos.is_empty() {
                return Err("Configure a custom shortcut for at least one platform".into());
            }
            for keys in [windows, macos] {
                if !keys.is_empty() {
                    chord_keys(keys)?;
                }
            }
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutRequest {
    pub source: Boot,
    pub target: Boot,
    pub source_instance: [u8; 16],
    pub target_instance: [u8; 16],
    pub id: u64,
    pub action: NativeShortcutAction,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_presets_become_editable_chords_without_losing_rule_identity() {
        for (kind, windows, macos) in [
            ("show_desktop", vec!["Meta", "D"], vec!["F11"]),
            ("lock_screen", vec!["Meta", "L"], vec!["Ctrl", "Meta", "Q"]),
        ] {
            let value = serde_json::json!({"id":"my-rule","name":"我的映射","keys":["Ctrl","F8"],
                "enabled":true,"scope":"selected","include_self":false,"devices":["02".repeat(32)],
                "action":{"kind":kind}});
            let migrated: ScopedShortcut = serde_json::from_value(value).unwrap();
            assert_eq!(migrated.id, "my-rule");
            assert_eq!(migrated.name, "我的映射");
            assert_eq!(migrated.keys, vec!["Ctrl", "F8"]);
            assert!(migrated.enabled);
            assert_eq!(migrated.scope, ShortcutScope::Selected);
            assert!(!migrated.include_self);
            assert_eq!(migrated.devices, vec!["02".repeat(32)]);
            let serialized = serde_json::to_value(&migrated).unwrap();
            assert_eq!(
                serialized["action"],
                serde_json::json!({"kind":"custom","windows":windows,"macos":macos})
            );
            assert_eq!(serde_json::from_value::<ScopedShortcut>(serialized).unwrap(), migrated);
        }
    }

    #[test]
    fn five_named_mappings_are_accepted_and_a_sixth_or_blank_name_is_rejected() {
        let mut rules = Vec::new();
        for index in 0..MAX_BINDINGS {
            let mut rule = defaults().remove(0);
            rule.id = format!("rule-{index}");
            rule.name = format!("映射 {index}");
            rule.keys = vec!["Ctrl".into(), format!("F{}", index + 1)];
            rules.push(rule);
        }
        assert!(validate(&rules).is_ok());
        let mut extra = rules[0].clone();
        extra.id = "extra".into();
        extra.keys = vec!["Ctrl".into(), "F10".into()];
        rules.push(extra);
        assert!(validate(&rules).unwrap_err().contains("Too many"));
        rules.pop();
        rules[0].name = "  ".into();
        assert!(validate(&rules).is_err());
        assert!(validate(&[]).is_ok());
    }
}
