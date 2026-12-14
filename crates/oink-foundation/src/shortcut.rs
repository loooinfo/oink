//! One-shot native actions, independent of pointer focus and key transforms.
use crate::input::KeyCode;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NativeShortcutAction {
    ShowDesktop,
    LockScreen,
    Keys(Vec<KeyCode>),
}
