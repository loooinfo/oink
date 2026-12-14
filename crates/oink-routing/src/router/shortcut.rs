//! Each request executes on its named receiver, without forwarding to focus.
use super::*;
use crate::shortcut::{self, NativeShortcutAction, ScopedShortcut, ShortcutRequest, ShortcutScope};
use oink_foundation::session::Boot;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug)]
pub struct ShortcutPermit(Arc<AtomicBool>);
impl PartialEq for ShortcutPermit {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl ShortcutPermit {
    pub fn take(&self) -> bool {
        self.0.swap(false, Ordering::AcqRel)
    }
}
struct Pending {
    held: BTreeSet<KeyCode>,
    expires: Micros,
    requests: Vec<ShortcutRequest>,
}
#[derive(Default)]
pub(super) struct State {
    bindings: Vec<(crate::Chord, ScopedShortcut)>,
    capable: HashSet<DeviceId>,
    block_remote: bool,
    next_id: u64,
    pending: Vec<Pending>,
    seen: HashMap<(Boot, [u8; 16]), u64>,
    permits: Vec<(ShortcutRequest, ShortcutPermit)>,
    recording: Option<Recording>,
    recorded_keys: BTreeSet<KeyCode>,
}
struct Recording {
    token: String,
    expires: Micros,
    held: BTreeSet<KeyCode>,
    completed: bool,
}
impl Router {
    /// Local permission changes also revoke remote actions still in the native queue.
    pub fn set_accept_scoped_shortcuts(&mut self, enabled: bool) {
        self.shortcuts.block_remote = !enabled;
        self.refresh_shortcut_permits();
    }
    /// Capture physical keyboard input before hotkey matching or forwarding.
    /// Cancellation leaves swallowed DOWNs owned until their physical UPs arrive.
    pub fn record_scoped_shortcut(&mut self, token: String, active: bool, now: Micros) -> bool {
        if active {
            if self.paused || self.fully_paused || !self.capture_available {
                return false;
            }
            self.shortcuts.recording = Some(Recording {
                token,
                expires: now.saturating_add(60_000_000),
                held: self
                    .physical_keys
                    .iter()
                    .chain(self.shortcuts.recorded_keys.iter())
                    .copied()
                    .collect(),
                completed: false,
            });
            self.shortcuts.pending.clear();
        } else if self
            .shortcuts
            .recording
            .as_ref()
            .is_some_and(|recording| recording.token == token)
        {
            self.shortcuts.recording = None;
        }
        true
    }
    pub(super) fn keyboard_shortcut_event(&mut self, event: &CapturedEvent, now: Micros) -> Option<Disposition> {
        let InputEvent::Key { code, pressed } = event.event else {
            return None;
        };
        // Third-party injected input and remote sources cannot complete a local recorder.
        if !event.physical {
            return None;
        }
        if self
            .shortcuts
            .recording
            .as_ref()
            .is_some_and(|recording| now >= recording.expires)
        {
            self.shortcuts.recording = None;
        }
        let consumed = self.shortcuts.recorded_keys.contains(&code);
        if !pressed {
            if let Some(recording) = &mut self.shortcuts.recording {
                recording.held.remove(&code);
            }
            self.shortcuts.recorded_keys.remove(&code);
            return consumed.then_some(Disposition::Swallow);
        }
        if consumed {
            return Some(Disposition::Swallow);
        }
        let Some(recording) = &mut self.shortcuts.recording else {
            // Do not leak another key into modifiers whose DOWN was swallowed.
            if !self.shortcuts.recorded_keys.is_empty() && !self.physical_keys.contains(&code) {
                self.shortcuts.recorded_keys.insert(code);
                return Some(Disposition::Swallow);
            }
            return None;
        };
        if !recording.held.insert(code) {
            // Repeat of a key held before admission; its UP must still reach its owner.
            return Some(Disposition::Swallow);
        }
        self.shortcuts.recorded_keys.insert(code);
        if !code.is_modifier() && code != KeyCode::APPLE_FN && !recording.completed {
            let held = Mods::held(recording.held.iter().copied());
            let mut keys: Vec<String> = [
                (Mods::CTRL, "Ctrl"),
                (Mods::ALT, "Alt"),
                (Mods::SHIFT, "Shift"),
                (Mods::META, "Meta"),
            ]
            .into_iter()
            .filter(|(modifier, _)| held.contains(*modifier))
            .map(|(_, name)| name.into())
            .collect();
            // Unsupported keys are reported for rejection rather than reaching the OS.
            keys.push(crate::hotkey::key_name(code).unwrap_or_else(|| format!("Unsupported({})", code.0)));
            recording.completed = true;
            self.out.push(Output::Status(StatusEvent::KeyboardShortcutRecorded {
                token: recording.token.clone(),
                keys,
            }));
            self.mask_menu_keys();
        }
        Some(Disposition::Swallow)
    }
    /// Called only for a backend-attested lost-UP reconciliation, never injected input.
    pub fn release_recorded_shortcut_key(&mut self, event: &CapturedEvent) -> bool {
        let InputEvent::Key { code, pressed: false } = event.event else {
            return false;
        };
        if event.physical || !self.shortcuts.recorded_keys.remove(&code) {
            return false;
        }
        if let Some(recording) = &mut self.shortcuts.recording {
            recording.held.remove(&code);
        }
        true
    }
    pub(super) fn cancel_keyboard_shortcut_recording(&mut self) {
        if let Some(recording) = self.shortcuts.recording.take()
            && !recording.completed
        {
            // An empty result terminates the matching UI recorder after a
            // capture generation ends, before it can show a stale recording state.
            self.out.push(Output::Status(StatusEvent::KeyboardShortcutRecorded {
                token: recording.token,
                keys: Vec::new(),
            }));
        }
    }
    pub(super) fn reset_keyboard_shortcut_recording(&mut self) {
        self.cancel_keyboard_shortcut_recording();
        self.shortcuts.recorded_keys.clear();
    }
    pub fn set_scoped_shortcuts(&mut self, bindings: Vec<ScopedShortcut>) {
        let bindings: Vec<_> = bindings
            .into_iter()
            .take(shortcut::MAX_BINDINGS)
            .filter(|b| b.enabled)
            .filter_map(|b| crate::Chord::parse(&b.keys).ok().map(|chord| (chord, b)))
            .collect();
        if self.shortcuts.bindings == bindings {
            return;
        }
        self.shortcuts.pending.clear();
        self.shortcuts.bindings = bindings;
    }
    pub fn set_peer_scoped_shortcuts(&mut self, peer: DeviceId, capable: bool) {
        if capable {
            self.shortcuts.capable.insert(peer);
        } else {
            self.shortcuts.capable.remove(&peer);
            for pending in &mut self.shortcuts.pending {
                pending.requests.retain(|request| request.target.device_id != peer);
            }
        }
        self.refresh_shortcut_permits();
    }
    pub(super) fn scoped_shortcut_matching(&self, key: KeyCode, mods: Mods, now: Micros) -> Option<String> {
        if self.paused
            || !self.capture_available
            || self
                .shortcuts
                .recording
                .as_ref()
                .is_some_and(|recording| now < recording.expires)
        {
            return None;
        }
        self.shortcuts
            .bindings
            .iter()
            .find(|(chord, _)| chord.key == key && chord.mods == mods)
            .map(|(_, b)| format!("{}{}", shortcut::ACTION_PREFIX, b.id))
    }
    pub(super) fn begin_scoped_shortcut(&mut self, action: &str, code: KeyCode, now: Micros) {
        let Some(id) = action.strip_prefix(shortcut::ACTION_PREFIX) else {
            return;
        };
        let Some(binding) = self
            .shortcuts
            .bindings
            .iter()
            .find(|(_, b)| b.id == id)
            .map(|(_, b)| b.clone())
        else {
            return;
        };
        if self.shortcuts.pending.len() >= shortcut::MAX_BINDINGS {
            return;
        }
        let mut requests = Vec::new();
        for target in self.online_set() {
            if target == self.me() && !binding.include_self {
                continue;
            }
            if (binding.scope == ShortcutScope::Current && target != self.holder)
                || (binding.scope == ShortcutScope::Selected
                    && !binding
                        .devices
                        .iter()
                        .any(|id| id.eq_ignore_ascii_case(&target.to_hex())))
            {
                continue;
            }
            if target != self.me() && !self.shortcuts.capable.contains(&target) {
                continue;
            }
            let os = if target == self.me() {
                self.cfg.os
            } else {
                self.peers[&target].os
            };
            let Some(native) = binding.action.native(os) else {
                continue;
            };
            let Some(boot) = self.admitted_boots.get(&target).copied() else {
                continue;
            };
            let instance = if target == self.me() {
                Some(self.session)
            } else {
                self.peers.get(&target).and_then(|p| p.session)
            };
            let Some(target_instance) = instance else {
                continue;
            };
            requests.push(ShortcutRequest {
                source: self.cfg.boot,
                target: boot,
                source_instance: self.session,
                target_instance,
                id: 0,
                action: native,
            });
        }
        let held = self
            .keys
            .keys()
            .copied()
            .filter(|key| key.is_modifier() || *key == code)
            .collect();
        self.shortcuts.pending.push(Pending {
            held,
            expires: now + 5_000_000,
            requests,
        });
    }
    pub(super) fn flush_scoped_shortcuts(&mut self, now: Micros) {
        let pending = std::mem::take(&mut self.shortcuts.pending);
        for mut work in pending {
            if self.paused || self.fully_paused || !self.capture_available || now >= work.expires {
                continue;
            }
            if work.held.iter().any(|key| self.keys.contains_key(key)) {
                self.shortcuts.pending.push(work);
                continue;
            }
            // Number requests in execution order: overlapping triggers can be released in any order.
            self.shortcuts.next_id = self
                .shortcuts
                .next_id
                .checked_add(1)
                .expect("shortcut request IDs exhausted");
            // Submit remote requests before starting an action that could lock this machine.
            work.requests
                .sort_by_key(|request| request.target.device_id == self.cfg.boot.device_id);
            for mut request in work.requests {
                request.id = self.shortcuts.next_id;
                if !self.shortcut_target_current(&request) {
                    continue;
                }
                if request.target.device_id == self.me() {
                    self.receive_scoped_shortcut(self.me(), request);
                } else if self.shortcuts.capable.contains(&request.target.device_id) {
                    self.send(
                        request.target.device_id,
                        Message::Control(ControlMsg::ScopedShortcut(request)),
                    );
                }
            }
        }
    }
    fn shortcut_target_current(&self, request: &ShortcutRequest) -> bool {
        let target = request.target.device_id;
        self.admitted_boots.get(&target) == Some(&request.target)
            && self.input_ready(target)
            && if target == self.me() {
                request.target_instance == self.session
            } else {
                self.peers.get(&target).and_then(|p| p.session) == Some(request.target_instance)
            }
    }
    fn valid_scoped_shortcut(&self, request: &ShortcutRequest) -> bool {
        let source = request.source.device_id;
        request.target == self.cfg.boot
            && request.target_instance == self.session
            && request.id != 0
            && !self.paused
            && !self.fully_paused
            && self.capture_available
            && matches!(self.cfg.os, Os::Windows | Os::MacOS)
            && self.admitted_boots.get(&source) == Some(&request.source)
            && (if source == self.me() {
                request.source_instance == self.session
            } else {
                !self.shortcuts.block_remote
                    && self.shortcuts.capable.contains(&source)
                    && self.input_ready(source)
                    && self.peers.get(&source).and_then(|p| p.session) == Some(request.source_instance)
            })
            && match &request.action {
                NativeShortcutAction::Keys(keys) => {
                    !keys.is_empty()
                        && keys.len() <= 5
                        && keys.iter().all(|key| key.page() == 7 && *key != KeyCode::NONE)
                        && keys.iter().take(keys.len() - 1).all(|key| key.is_modifier())
                        && !keys.last().unwrap().is_modifier()
                        && keys.iter().collect::<HashSet<_>>().len() == keys.len()
                }
                _ => true,
            }
    }
    pub(super) fn receive_scoped_shortcut(&mut self, from: DeviceId, request: ShortcutRequest) {
        if from != request.source.device_id || !self.valid_scoped_shortcut(&request) {
            return;
        }
        self.refresh_shortcut_permits();
        let source = (request.source, request.source_instance);
        if self.shortcuts.seen.get(&source).is_some_and(|id| *id >= request.id) || self.shortcuts.permits.len() >= 64 {
            return;
        }
        self.shortcuts.seen.insert(source, request.id);
        let permit = ShortcutPermit(Arc::new(AtomicBool::new(true)));
        self.shortcuts.permits.push((request.clone(), permit.clone()));
        self.out.push(Output::ExecuteShortcut {
            action: request.action,
            permit,
        });
    }
    pub(super) fn refresh_shortcut_permits(&mut self) {
        let permits = std::mem::take(&mut self.shortcuts.permits);
        for (request, permit) in permits {
            // If every queue/output clone was dropped, retire its permit instead of leaking a slot.
            if !self.valid_scoped_shortcut(&request) || Arc::strong_count(&permit.0) == 1 {
                permit.0.store(false, Ordering::Release);
            } else if permit.0.load(Ordering::Acquire) {
                self.shortcuts.permits.push((request, permit));
            }
        }
        self.shortcuts.seen.retain(|(boot, instance), _| {
            self.admitted_boots.get(&boot.device_id) == Some(boot)
                && if boot.device_id == self.cfg.boot.device_id {
                    *instance == self.session
                } else {
                    self.peers.get(&boot.device_id).and_then(|p| p.session) == Some(*instance)
                }
        });
        if self.paused || self.fully_paused || !self.capture_available {
            self.shortcuts.pending.clear();
        }
    }
    pub(super) fn shortcut_deadline(&self) -> Option<Micros> {
        self.shortcuts.pending.iter().map(|p| p.expires).min()
    }
}
impl Drop for State {
    fn drop(&mut self) {
        for (_, permit) in &self.permits {
            permit.0.store(false, Ordering::Release);
        }
    }
}
