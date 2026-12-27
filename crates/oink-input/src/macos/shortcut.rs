//! One complete tagged shortcut; no modification to routed held-key bookkeeping.
use super::{inject, keymap, sysevent};
use crate::{Gesture, GesturePhase, InputError, KeyCode, SwipeAxis};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventFlags, CGEventSource, CGEventSourceStateID, CGEventTapLocation,
};
use oink_foundation::shortcut::NativeShortcutAction;

pub(super) fn execute(action: &NativeShortcutAction) -> Result<(), InputError> {
    match action {
        NativeShortcutAction::ShowDesktop => {
            // A spread is an explicit show operation, independent of the F11 preference.
            for (phase, progress) in [
                (GesturePhase::Began, 0.0),
                (GesturePhase::Changed, 1.0),
                (GesturePhase::Ended, 1.0),
            ] {
                if !sysevent::post_gesture(&Gesture::DockSwipe {
                    axis: SwipeAxis::Pinch,
                    phase,
                    progress,
                    velocity: 0.0,
                    inverted: None,
                }) {
                    return Err(InputError::Platform("Show Desktop gesture submission failed".into()));
                }
            }
            Ok(())
        }
        NativeShortcutAction::LockScreen => {
            post_keys(&[KeyCode::LEFT_CTRL, KeyCode::LEFT_GUI, KeyCode::keyboard(0x14)])
        }
        NativeShortcutAction::Keys(keys) => post_keys(keys),
    }
}

fn post_keys(keys: &[KeyCode]) -> Result<(), InputError> {
    crate::shortcut::wait_for_idle(|| {
        (0..8)
            .map(|side| KeyCode::keyboard(0xe0 + side))
            .chain(keys.iter().copied())
            .filter_map(keymap::hid_to_mac)
            .all(|key| !CGEventSource::key_state(CGEventSourceStateID::CombinedSessionState, key))
    })?;
    let source = CGEventSource::new(CGEventSourceStateID::Private)
        .ok_or_else(|| InputError::Platform("Cannot allocate shortcut event source".into()))?;
    CGEventSource::set_user_data(Some(&source), inject::MAGIC);
    let mut flags = CGEventFlags(0);
    let mut events = Vec::new();
    // Allocate the entire sequence before posting any DOWN.
    for (key, pressed) in keys
        .iter()
        .map(|k| (*k, true))
        .chain(keys.iter().rev().map(|k| (*k, false)))
    {
        let mac = keymap::hid_to_mac(key).ok_or(InputError::Unsupported)?;
        if let Some((mask, side)) = inject::modifier_flags(mac) {
            let bits = mask.0 | side;
            if pressed {
                flags.0 |= bits;
            } else {
                flags.0 &= !bits;
            }
        }
        let event = CGEvent::new_keyboard_event(Some(&source), mac, pressed)
            .ok_or_else(|| InputError::Platform("Cannot allocate shortcut key event".into()))?;
        CGEvent::set_flags(Some(&event), flags);
        CGEvent::set_integer_value_field(Some(&event), CGEventField::EventSourceUserData, inject::MAGIC);
        events.push(event);
    }
    for event in events {
        CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
    }
    Ok(())
}
