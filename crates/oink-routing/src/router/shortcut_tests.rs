use super::*;
use crate::shortcut::{self, NativeShortcutAction, ScopedShortcut, ShortcutAction, ShortcutRequest, ShortcutScope};

const A: DeviceId = DeviceId([1; 32]);
const B: DeviceId = DeviceId([2; 32]);
const C: DeviceId = DeviceId([3; 32]);
const D: KeyCode = KeyCode::keyboard(0x07);

#[test]
fn receiving_can_be_disabled_without_blocking_local_actions_or_sending() {
    let mut source = router(A, Os::Windows);
    source.set_accept_scoped_shortcuts(false);
    source.set_scoped_shortcuts(vec![binding()]);
    down(&mut source);
    let outputs = up(&mut source);
    assert!(outputs.iter().any(|o| matches!(o, Output::ExecuteShortcut { .. })));
    assert_eq!(requests(&outputs).len(), 2);
    let request = requests(&outputs)
        .into_iter()
        .find(|r| r.target.device_id == B)
        .unwrap();
    let mut target = router(B, Os::Windows);
    target.set_accept_scoped_shortcuts(false);
    target.input_message(A, Message::Control(ControlMsg::ScopedShortcut(request.clone())), 5);
    assert!(
        !target
            .drain_outputs()
            .iter()
            .any(|o| matches!(o, Output::ExecuteShortcut { .. }))
    );
    target.set_accept_scoped_shortcuts(true);
    target.input_message(A, Message::Control(ControlMsg::ScopedShortcut(request)), 6);
    assert!(
        target
            .drain_outputs()
            .iter()
            .any(|o| matches!(o, Output::ExecuteShortcut { .. }))
    );
}

#[test]
fn disabling_receiving_revokes_queued_remote_actions_and_keeps_local_permits() {
    let mut source = router(A, Os::Windows);
    source.set_scoped_shortcuts(vec![binding()]);
    down(&mut source);
    let outputs = up(&mut source);
    let local = outputs
        .iter()
        .find_map(|o| match o {
            Output::ExecuteShortcut { permit, .. } => Some(permit.clone()),
            _ => None,
        })
        .unwrap();
    let request = requests(&outputs)
        .into_iter()
        .find(|r| r.target.device_id == B)
        .unwrap();
    let mut target = router(B, Os::Windows);
    target.input_message(A, Message::Control(ControlMsg::ScopedShortcut(request.clone())), 5);
    let remote = target
        .drain_outputs()
        .into_iter()
        .find_map(|o| match o {
            Output::ExecuteShortcut { permit, .. } => Some(permit),
            _ => None,
        })
        .unwrap();
    target.set_accept_scoped_shortcuts(false);
    target.set_accept_scoped_shortcuts(true);
    assert!(!remote.take());
    target.input_message(A, Message::Control(ControlMsg::ScopedShortcut(request)), 6);
    assert!(
        !target
            .drain_outputs()
            .iter()
            .any(|o| matches!(o, Output::ExecuteShortcut { .. }))
    );
    source.set_accept_scoped_shortcuts(false);
    assert!(local.take());
}

#[test]
fn recording_lease_suppresses_actions_and_is_token_bound_and_expiring() {
    let mut source = router(A, Os::Windows);
    source.set_scoped_shortcuts(vec![binding()]);
    source.record_scoped_shortcut("old".into(), true, 0);
    source.record_scoped_shortcut("new".into(), true, 1);
    source.record_scoped_shortcut("old".into(), false, 2);
    let mods = Mods::CTRL | Mods::ALT | Mods::SHIFT;
    assert!(source.scoped_shortcut_matching(D, mods, 3).is_none());
    for code in [KeyCode::LEFT_CTRL, KeyCode::LEFT_ALT, KeyCode::LEFT_SHIFT, D] {
        key(&mut source, code, true, 3);
    }
    assert!(requests(&up(&mut source)).is_empty());
    assert!(source.scoped_shortcut_matching(D, mods, 60_000_001).is_some());
    source.record_scoped_shortcut("new".into(), false, 4);
    down(&mut source);
    assert_eq!(requests(&up(&mut source)).len(), 2);
    // Starting a recorder also discards a trigger still waiting for its UPs.
    down(&mut source);
    source.record_scoped_shortcut("next".into(), true, 5);
    assert!(requests(&up(&mut source)).is_empty());
}

#[test]
fn discarded_outputs_do_not_exhaust_native_permit_slots() {
    let mut source = router(A, Os::Windows);
    source.set_scoped_shortcuts(vec![binding()]);
    down(&mut source);
    let mut request = requests(&up(&mut source))
        .into_iter()
        .find(|r| r.target.device_id == B)
        .unwrap();
    let mut target = router(B, Os::Windows);
    for id in 1..=100 {
        request.id = id;
        target.input_message(A, Message::Control(ControlMsg::ScopedShortcut(request.clone())), id);
        let outputs = target.drain_outputs();
        assert!(
            outputs.iter().any(|o| matches!(o, Output::ExecuteShortcut { .. })),
            "request {id}"
        );
        drop(outputs);
    }
}

fn router(me: DeviceId, os: Os) -> Router {
    let mut r = Router::new(
        RouterConfig::new(
            oink_foundation::session::Boot {
                device_id: me,
                nonce: [me.0[0]; 16],
            },
            "test",
            os,
        ),
        Arc::new(crate::SimpleLayout::new()),
    );
    r.session = [me.0[0]; 16];
    for peer in [A, B, C].into_iter().filter(|peer| *peer != me) {
        r.test_connect(peer, 0);
        let state = r.peers.get_mut(&peer).unwrap();
        state.os = if peer == C { Os::MacOS } else { Os::Windows };
        state.focus_ready = true;
        r.set_peer_scoped_shortcuts(peer, true);
    }
    r.holder = B;
    r.claim = B;
    r.epoch = 7;
    r.fresh_join = false;
    r.focus_joined = true;
    r.focus_scope = Some(FocusScope {
        members: vec![(A, [1; 16]), (B, [2; 16]), (C, [3; 16])],
    });
    r.drain_outputs();
    r
}
fn binding() -> ScopedShortcut {
    let mut b = shortcut::defaults().remove(0);
    b.enabled = true;
    b
}
fn key(r: &mut Router, code: KeyCode, pressed: bool, now: Micros) -> Disposition {
    r.on_local_event(
        &CapturedEvent {
            event: InputEvent::Key { code, pressed },
            physical: true,
            source: SourceKind::Keyboard,
            time_us: now,
            cursor: None,
        },
        now,
    )
}
fn down(r: &mut Router) {
    for code in [KeyCode::LEFT_CTRL, KeyCode::LEFT_ALT, KeyCode::LEFT_SHIFT] {
        key(r, code, true, 1);
    }
    r.drain_outputs();
    assert_eq!(key(r, D, true, 2), Disposition::Swallow);
}
fn up(r: &mut Router) -> Vec<Output> {
    key(r, D, false, 3);
    for code in [KeyCode::LEFT_CTRL, KeyCode::LEFT_ALT, KeyCode::LEFT_SHIFT] {
        key(r, code, false, 4);
    }
    r.drain_outputs()
}
fn requests(outputs: &[Output]) -> Vec<ShortcutRequest> {
    outputs
        .iter()
        .filter_map(|o| match o {
            Output::Send {
                msg: Message::Control(ControlMsg::ScopedShortcut(request)),
                ..
            } => Some(request.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn all_targets_execute_once_after_trigger_releases_without_changing_focus() {
    let mut source = router(A, Os::Windows);
    source.set_scoped_shortcuts(vec![binding()]);
    down(&mut source);
    key(&mut source, D, true, 2);
    assert!(!source.drain_outputs().iter().any(|o| matches!(
        o,
        Output::ExecuteShortcut { .. }
            | Output::Send {
                msg: Message::Control(ControlMsg::ScopedShortcut(_)),
                ..
            }
    )));
    let outputs = up(&mut source);
    assert_eq!(source.holder, B);
    assert_eq!(requests(&outputs).len(), 2);
    assert_eq!(
        outputs
            .iter()
            .filter(|o| matches!(o, Output::ExecuteShortcut { .. }))
            .count(),
        1
    );
    let action_at = outputs
        .iter()
        .position(|o| {
            matches!(
                o,
                Output::Send {
                    to: B,
                    msg: Message::Control(ControlMsg::ScopedShortcut(_)),
                    ..
                }
            )
        })
        .unwrap();
    assert!(outputs[..action_at].iter().any(|o| matches!(
        o,
        Output::Send {
            to: B,
            msg: Message::Input(InputMsg::Key {
                code: KeyCode::LEFT_SHIFT,
                pressed: false
            }),
            ..
        }
    )));
    let request = requests(&outputs)
        .into_iter()
        .find(|r| r.target.device_id == C)
        .unwrap();
    let mut target = router(C, Os::MacOS);
    target.input_message(A, Message::Control(ControlMsg::ScopedShortcut(request.clone())), 5);
    let delivered = target.drain_outputs();
    assert!(delivered.iter().any(|o| matches!(
        o,
        Output::ExecuteShortcut {
            action: NativeShortcutAction::Keys(keys),
            ..
        }
        if *keys == vec![KeyCode::keyboard(0x44)]
    )));
    assert!(!delivered.iter().any(|o| matches!(
        o,
        Output::Send {
            msg: Message::Control(ControlMsg::ScopedShortcut(_)),
            ..
        }
    )));
    assert_eq!(target.holder, B);
    target.input_message(A, Message::Control(ControlMsg::ScopedShortcut(request)), 6);
    assert!(
        !target
            .drain_outputs()
            .iter()
            .any(|o| matches!(o, Output::ExecuteShortcut { .. }))
    );
}

#[test]
fn current_target_is_pinned_at_key_down_and_self_can_be_excluded() {
    let mut source = router(A, Os::Windows);
    let mut rule = binding();
    rule.scope = ShortcutScope::Current;
    source.set_scoped_shortcuts(vec![rule]);
    down(&mut source);
    source.holder = C;
    assert_eq!(
        requests(&up(&mut source))
            .iter()
            .map(|r| r.target.device_id)
            .collect::<Vec<_>>(),
        vec![B]
    );
    let mut rule = binding();
    rule.include_self = false;
    source.set_scoped_shortcuts(vec![rule]);
    down(&mut source);
    let outputs = up(&mut source);
    assert_eq!(requests(&outputs).len(), 2);
    assert!(!outputs.iter().any(|o| matches!(o, Output::ExecuteShortcut { .. })));
}

#[test]
fn selected_targets_skip_old_disconnected_and_unconfigured_platforms() {
    let mut source = router(A, Os::Windows);
    let mut rule = binding();
    rule.scope = ShortcutScope::Selected;
    rule.devices = vec![B.to_hex()];
    source.set_scoped_shortcuts(vec![rule]);
    down(&mut source);
    assert_eq!(
        requests(&up(&mut source))
            .iter()
            .map(|r| r.target.device_id)
            .collect::<Vec<_>>(),
        vec![B]
    );
    source.set_peer_scoped_shortcuts(B, false);
    source.test_disconnect(C, 0);
    source.set_scoped_shortcuts(vec![binding()]);
    down(&mut source);
    assert!(requests(&up(&mut source)).is_empty());
    let mut source = router(A, Os::Windows);
    let mut rule = binding();
    rule.action = ShortcutAction::Custom {
        windows: vec!["Ctrl".into(), "X".into()],
        macos: Vec::new(),
    };
    source.set_scoped_shortcuts(vec![rule]);
    down(&mut source);
    let request = requests(&up(&mut source)).remove(0);
    assert_eq!(request.target.device_id, B);
    assert_eq!(
        request.action,
        NativeShortcutAction::Keys(vec![KeyCode::LEFT_CTRL, KeyCode::keyboard(0x1b)])
    );
}

#[test]
fn receiver_fences_source_target_instance_capability_pause_and_duplicate_ids() {
    let mut source = router(A, Os::Windows);
    source.set_scoped_shortcuts(vec![binding()]);
    down(&mut source);
    let valid = requests(&up(&mut source))
        .into_iter()
        .find(|r| r.target.device_id == B)
        .unwrap();
    for case in 0..7 {
        let mut target = router(B, Os::Windows);
        let mut request = valid.clone();
        match case {
            0 => request.target.nonce = [9; 16],
            1 => request.source.nonce = [9; 16],
            2 => request.target_instance = [9; 16],
            3 => request.source_instance = [9; 16],
            4 => target.set_peer_scoped_shortcuts(A, false),
            5 => {
                target.set_paused(true);
            }
            6 => request.action = NativeShortcutAction::Keys(vec![KeyCode::LEFT_CTRL]),
            _ => unreachable!(),
        }
        target.drain_outputs();
        target.input_message(A, Message::Control(ControlMsg::ScopedShortcut(request)), 5);
        assert!(
            !target
                .drain_outputs()
                .iter()
                .any(|o| matches!(o, Output::ExecuteShortcut { .. })),
            "case {case}"
        );
    }
    let mut target = router(B, Os::Windows);
    target.input_message(A, Message::Control(ControlMsg::ScopedShortcut(valid)), 5);
    let permit = target
        .drain_outputs()
        .into_iter()
        .find_map(|o| match o {
            Output::ExecuteShortcut { permit, .. } => Some(permit),
            _ => None,
        })
        .unwrap();
    target.test_disconnect(A, 6);
    target.drain_outputs();
    assert!(!permit.take());
}

#[test]
fn queued_source_action_expires_and_never_moves_to_a_reconnected_instance() {
    let mut source = router(A, Os::Windows);
    source.set_scoped_shortcuts(vec![binding()]);
    down(&mut source);
    source.peers.get_mut(&B).unwrap().session = Some([9; 16]);
    assert!(!requests(&up(&mut source)).iter().any(|r| r.target.device_id == B));
    down(&mut source);
    source.tick(6_000_000);
    assert!(requests(&up(&mut source)).is_empty());
}

#[test]
fn unchanged_settings_preserve_pending_but_disconnect_revokes_the_target_even_after_reconnect() {
    let mut source = router(A, Os::Windows);
    source.set_scoped_shortcuts(vec![binding()]);
    down(&mut source);
    source.set_scoped_shortcuts(vec![binding()]);
    source.set_peer_scoped_shortcuts(B, false);
    source.set_peer_scoped_shortcuts(B, true);
    let outputs = up(&mut source);
    assert_eq!(
        requests(&outputs)
            .iter()
            .map(|r| r.target.device_id)
            .collect::<Vec<_>>(),
        vec![C]
    );
    assert!(outputs.iter().any(|o| matches!(o, Output::ExecuteShortcut { .. })));
}

#[test]
fn overlapping_triggers_number_requests_in_release_order_so_both_execute() {
    let mut source = router(A, Os::Windows);
    let mut lock = binding();
    lock.id = "second".into();
    lock.name = "第二组".into();
    lock.keys = vec!["Ctrl".into(), "Alt".into(), "Shift".into(), "K".into()];
    lock.enabled = true;
    source.set_scoped_shortcuts(vec![binding(), lock]);
    down(&mut source);
    let k = KeyCode::keyboard(0x0e);
    key(&mut source, k, true, 2);
    for code in [KeyCode::LEFT_CTRL, KeyCode::LEFT_ALT, KeyCode::LEFT_SHIFT] {
        key(&mut source, code, false, 3);
    }
    source.drain_outputs();
    key(&mut source, k, false, 4);
    let first = requests(&source.drain_outputs())
        .into_iter()
        .find(|r| r.target.device_id == B)
        .unwrap();
    key(&mut source, D, false, 5);
    let second = requests(&source.drain_outputs())
        .into_iter()
        .find(|r| r.target.device_id == B)
        .unwrap();
    assert!(first.id < second.id);
    let mut target = router(B, Os::Windows);
    for request in [first, second] {
        target.input_message(A, Message::Control(ControlMsg::ScopedShortcut(request)), 6);
    }
    assert_eq!(
        target
            .drain_outputs()
            .iter()
            .filter(|o| matches!(o, Output::ExecuteShortcut { .. }))
            .count(),
        2
    );
}

#[test]
fn rule_validation_rejects_missing_custom_keys_duplicate_triggers_and_empty_selection() {
    let rule = binding();
    assert!(shortcut::validate(std::slice::from_ref(&rule)).is_ok());
    let mut second = rule.clone();
    second.id = "second".into();
    assert!(shortcut::validate(&[rule.clone(), second]).is_err());
    let mut selected = rule.clone();
    selected.scope = ShortcutScope::Selected;
    assert!(shortcut::validate(&[selected]).is_err());
    let mut custom = rule;
    custom.action = ShortcutAction::Custom {
        windows: Vec::new(),
        macos: Vec::new(),
    };
    assert!(shortcut::validate(&[custom]).is_err());
}

#[test]
fn desktop_example_sends_win_d_again_on_the_next_press_without_changing_focus() {
    let mut source = router(A, Os::Windows);
    let mut rule = binding();
    rule.scope = ShortcutScope::Selected;
    rule.devices = vec![B.to_hex()];
    rule.include_self = false;
    source.set_scoped_shortcuts(vec![rule]);
    let mut target = router(B, Os::Windows);
    let mut previous_id = 0;
    for _ in 0..2 {
        down(&mut source);
        let request = requests(&up(&mut source)).remove(0);
        assert!(request.id > previous_id);
        previous_id = request.id;
        assert_eq!(request.action, NativeShortcutAction::Keys(vec![KeyCode::LEFT_GUI, D]));
        target.input_message(A, Message::Control(ControlMsg::ScopedShortcut(request)), 6);
        assert!(target.drain_outputs().iter().any(|o| matches!(o,
            Output::ExecuteShortcut { action: NativeShortcutAction::Keys(keys), .. }
                if *keys == vec![KeyCode::LEFT_GUI, D])));
        assert_eq!(source.holder, B);
        assert_eq!(target.holder, B);
    }
}

#[test]
fn recording_consumes_system_chords_and_their_release_tail() {
    let mut r = router(A, Os::Windows);
    r.holder = A;
    r.claim = A;
    r.record_scoped_shortcut("capture".into(), true, 0);
    assert_eq!(key(&mut r, KeyCode::LEFT_GUI, true, 1), Disposition::Swallow);
    assert_eq!(key(&mut r, D, true, 2), Disposition::Swallow);
    r.record_scoped_shortcut("capture".into(), false, 3);
    assert_eq!(key(&mut r, D, true, 4), Disposition::Swallow);
    assert_eq!(key(&mut r, D, false, 5), Disposition::Swallow);
    assert_eq!(key(&mut r, KeyCode::LEFT_GUI, false, 6), Disposition::Swallow);
    assert!(r.keys.is_empty());
}

#[test]
fn native_recording_reports_once_without_forwarding_or_running_existing_hotkeys() {
    for local in [true, false] {
        let mut r = router(A, Os::Windows);
        if local {
            r.holder = A;
            r.claim = A;
        }
        r.set_scoped_shortcuts(vec![binding()]);
        r.set_hotkeys(vec![crate::HotkeyBinding {
            chord: crate::Chord::parse(&["Ctrl", "Alt", "Shift", "D"]).unwrap(),
            action: "toggle_sharing".into(),
        }]);
        assert!(r.record_scoped_shortcut("capture".into(), true, 0));
        down(&mut r);
        assert_eq!(key(&mut r, D, true, 3), Disposition::Swallow);
        let outputs = r.drain_outputs();
        assert!(outputs.iter().all(
            |o| matches!(o, Output::Status(StatusEvent::KeyboardShortcutRecorded { token, keys })
            if token == "capture" && keys == &["Ctrl", "Alt", "Shift", "D"])
        ));
        assert_eq!(outputs.len(), 1);
        r.record_scoped_shortcut("capture".into(), false, 4);
        assert!(up(&mut r).is_empty());
        assert!(r.keys.is_empty());
        down(&mut r);
        assert!(
            up(&mut r)
                .iter()
                .any(|o| matches!(o, Output::Status(StatusEvent::Hotkey { .. })))
        );
    }
}

#[test]
fn recording_preserves_keys_pressed_before_admission_and_ignores_injected_input() {
    let mut r = router(A, Os::Windows);
    r.holder = A;
    r.claim = A;
    assert_eq!(key(&mut r, KeyCode::LEFT_CTRL, true, 0), Disposition::Pass);
    r.drain_outputs();
    r.record_scoped_shortcut("capture".into(), true, 1);
    let injected = CapturedEvent {
        event: InputEvent::Key { code: D, pressed: true },
        physical: false,
        source: SourceKind::Unknown,
        time_us: 2,
        cursor: None,
    };
    r.on_local_event(&injected, 2);
    let release = CapturedEvent {
        event: InputEvent::Key {
            code: D,
            pressed: false,
        },
        ..injected
    };
    r.on_local_event(&release, 2);
    assert!(
        !r.drain_outputs()
            .iter()
            .any(|o| matches!(o, Output::Status(StatusEvent::KeyboardShortcutRecorded { .. })))
    );
    assert_eq!(key(&mut r, D, true, 3), Disposition::Swallow);
    assert!(r.drain_outputs().iter().any(
        |o| matches!(o, Output::Status(StatusEvent::KeyboardShortcutRecorded { keys, .. }) if keys == &["Ctrl", "D"])
    ));
    r.record_scoped_shortcut("capture".into(), false, 4);
    assert_eq!(key(&mut r, D, false, 5), Disposition::Swallow);
    assert_eq!(key(&mut r, KeyCode::LEFT_CTRL, false, 6), Disposition::Pass);
    assert!(r.keys.is_empty());
}

#[test]
fn recording_expiry_retains_release_ownership_and_capture_loss_cancels_admission() {
    let mut r = router(A, Os::Windows);
    r.holder = A;
    r.claim = A;
    r.record_scoped_shortcut("capture".into(), true, 0);
    assert_eq!(key(&mut r, KeyCode::LEFT_ALT, true, 1), Disposition::Swallow);
    assert_eq!(key(&mut r, D, true, 60_000_001), Disposition::Swallow);
    assert!(r.drain_outputs().is_empty());
    assert_eq!(key(&mut r, D, false, 60_000_002), Disposition::Swallow);
    assert_eq!(key(&mut r, KeyCode::LEFT_ALT, false, 60_000_003), Disposition::Swallow);
    assert_eq!(key(&mut r, D, true, 60_000_004), Disposition::Pass);
    key(&mut r, D, false, 60_000_005);
    r.set_capture_available(false);
    assert!(!r.record_scoped_shortcut("offline".into(), true, 60_000_006));
    r.set_capture_available(true);
    assert!(r.record_scoped_shortcut("live".into(), true, 60_000_007));
    key(&mut r, KeyCode::LEFT_GUI, true, 60_000_008);
    r.set_capture_available(false);
    assert!(r.drain_outputs().iter().any(|o| matches!(o,
        Output::Status(StatusEvent::KeyboardShortcutRecorded { token, keys }) if token=="live" && keys.is_empty())));
    r.set_capture_available(true);
    assert_eq!(key(&mut r, D, true, 60_000_009), Disposition::Pass);
    key(&mut r, D, false, 60_000_010);
    r.set_fully_paused(true);
    assert!(!r.record_scoped_shortcut("paused".into(), true, 60_000_011));
}

#[test]
fn recorded_keyboard_names_roundtrip_supported_usages() {
    for usage in 0..=255 {
        let code = KeyCode::keyboard(usage);
        if let Some(name) = crate::hotkey::key_name(code) {
            assert_eq!(crate::hotkey::key_code(&name), Some(code));
        }
    }
    assert!(crate::hotkey::key_name(KeyCode::new(9, 3)).is_none());
}

#[test]
fn backend_attested_lost_release_retires_recorded_modifiers_without_accepting_injected_keys() {
    let mut r = router(A, Os::Windows);
    r.holder = A;
    r.claim = A;
    r.record_scoped_shortcut("capture".into(), true, 0);
    key(&mut r, KeyCode::LEFT_GUI, true, 1);
    r.record_scoped_shortcut("capture".into(), false, 2);
    let release = CapturedEvent {
        event: InputEvent::Key {
            code: KeyCode::LEFT_GUI,
            pressed: false,
        },
        physical: false,
        source: SourceKind::Keyboard,
        time_us: 3,
        cursor: None,
    };
    r.on_local_event(&release, 3);
    assert_eq!(key(&mut r, D, true, 4), Disposition::Swallow);
    key(&mut r, D, false, 5);
    assert!(r.release_recorded_shortcut_key(&release));
    assert!(!r.release_recorded_shortcut_key(&release));
    assert_eq!(key(&mut r, D, true, 6), Disposition::Pass);
}

#[test]
fn recording_masks_alt_or_win_pressed_before_admission_and_preserves_their_release() {
    let mut r = router(A, Os::Windows);
    r.holder = A;
    r.claim = A;
    assert_eq!(key(&mut r, KeyCode::LEFT_GUI, true, 0), Disposition::Pass);
    r.drain_outputs();
    r.record_scoped_shortcut("capture".into(), true, 1);
    assert_eq!(key(&mut r, D, true, 2), Disposition::Swallow);
    let outputs = r.drain_outputs();
    assert!(outputs.iter().any(|o| matches!(
        o,
        Output::Inject(InjectEvent::Key {
            code: KeyCode::MENU_MASK,
            ..
        })
    )));
    r.record_scoped_shortcut("capture".into(), false, 3);
    assert_eq!(key(&mut r, D, false, 4), Disposition::Swallow);
    assert_eq!(key(&mut r, KeyCode::LEFT_GUI, false, 5), Disposition::Pass);
}

#[test]
fn recording_ignores_fn_helper_and_records_the_function_key() {
    let mut r = router(A, Os::MacOS);
    r.holder = A;
    r.claim = A;
    r.record_scoped_shortcut("capture".into(), true, 0);
    assert_eq!(key(&mut r, KeyCode::APPLE_FN, true, 1), Disposition::Swallow);
    assert!(r.drain_outputs().is_empty());
    let f11 = crate::hotkey::key_code("F11").unwrap();
    assert_eq!(key(&mut r, f11, true, 2), Disposition::Swallow);
    assert!(r.drain_outputs().iter().any(|o| matches!(o,
        Output::Status(StatusEvent::KeyboardShortcutRecorded { keys, .. }) if keys==&["F11"])));
    r.record_scoped_shortcut("capture".into(), false, 3);
    assert_eq!(key(&mut r, f11, false, 4), Disposition::Swallow);
    assert_eq!(key(&mut r, KeyCode::APPLE_FN, false, 5), Disposition::Swallow);
    assert!(r.keys.is_empty());
}
