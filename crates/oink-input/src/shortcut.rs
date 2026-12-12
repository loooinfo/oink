//! One-shot shortcuts must not release or restore another keyboard owner's keys.
use crate::InputError;

/// Allow the final trigger UP to reach the OS. Busy targets are skipped, rather
/// than rewriting held-key state. Eight probes bound the wait on the native FIFO.
pub(crate) fn wait_for_idle(mut idle: impl FnMut() -> bool) -> Result<(), InputError> {
    for attempt in 0..8 {
        if idle() {
            return Ok(());
        }
        if attempt < 7 {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    Err(InputError::Platform("Shortcut skipped: target keyboard is busy".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_the_final_trigger_release_but_bounds_a_busy_target() {
        let mut calls = 0;
        assert!(
            wait_for_idle(|| {
                calls += 1;
                calls == 3
            })
            .is_ok()
        );
        assert_eq!(calls, 3);
        calls = 0;
        assert!(
            wait_for_idle(|| {
                calls += 1;
                false
            })
            .is_err()
        );
        assert_eq!(calls, 8);
    }
}
