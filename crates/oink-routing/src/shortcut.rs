//! Local shortcut rules and focus-independent, one-shot action requests.
use crate::{Chord, Mods, Os};
pub use oink_foundation::shortcut::NativeShortcutAction;
use oink_foundation::{input::KeyCode, session::Boot};
use serde::{Deserialize, Serialize};

pub const CAPABILITY: &str = "oink.input.scoped-shortcuts/1";
pub const ACTION_PREFIX: &str = "scoped_shortcut:";
pub const MAX_BINDINGS: usize = 32;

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
    pub action: ShortcutAction,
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
    [
        ("show-desktop", "显示桌面", "D", ShortcutAction::ShowDesktop),
        ("lock-screen", "锁定屏幕", "K", ShortcutAction::LockScreen),
    ]
    .into_iter()
    .map(|(id, name, key, action)| ScopedShortcut {
        id: id.into(),
        name: name.into(),
        keys: vec!["Ctrl".into(), "Alt".into(), "Shift".into(), key.into()],
        enabled: false,
        scope: ShortcutScope::All,
        include_self: true,
        devices: Vec::new(),
        action,
    })
    .collect()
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
