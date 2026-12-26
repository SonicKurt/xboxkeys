//! Decides, for each press and release, whether Windows gets to see it.

use std::collections::HashSet;

use crate::input::{F12, Input};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verdict {
    /// Hide it from Windows and from every other program.
    pub block: bool,
    /// It is a new press or a release, and not the keyboard repeating a held key.
    pub changed: bool,
    /// Ctrl+Shift+F12 was pressed.
    pub stop: bool,
}

#[derive(Default)]
pub struct Gate {
    mapped: HashSet<Input>,
    blocking: bool,
    held: HashSet<Input>,
    /// Held inputs whose press was hidden. Their release must be hidden too, and only theirs:
    /// if Windows sees one without the other, it thinks the key is stuck.
    hidden: HashSet<Input>,
}

impl Gate {
    /// Changes what is mapped. Keys that are held now keep the treatment their press got.
    pub fn configure(&mut self, mapped: HashSet<Input>, blocking: bool) {
        self.mapped = mapped;
        self.blocking = blocking;
    }

    /// Starts watching again. `held` are the inputs whose press Windows already saw.
    pub fn restart(&mut self, held: impl IntoIterator<Item = Input>) {
        self.hidden.clear();
        self.held = held.into_iter().collect();
    }

    pub fn is_held(&self, input: Input) -> bool {
        self.held.contains(&input)
    }

    /// `ours` means that xboxkeys itself would get the input.
    pub fn press(&mut self, input: Input, ours: bool) -> Verdict {
        if !self.held.insert(input) {
            return Verdict {
                block: self.hidden.contains(&input),
                changed: false,
                stop: false,
            };
        }
        let stop = input == F12
            && self.held.iter().any(|held| held.is_ctrl())
            && self.held.iter().any(|held| held.is_shift());
        let block = !stop && !ours && self.blocks(input);
        if block {
            self.hidden.insert(input);
        }
        Verdict {
            block,
            changed: true,
            stop,
        }
    }

    pub fn release(&mut self, input: Input) -> Verdict {
        let changed = self.held.remove(&input);
        Verdict {
            block: self.hidden.remove(&input),
            changed,
            stop: false,
        }
    }

    /// A press that is hidden whatever the settings are, because it is being recorded.
    pub fn hide(&mut self, input: Input) {
        self.held.insert(input);
        self.hidden.insert(input);
    }

    /// For the wheel, which has no release.
    pub fn blocks(&self, input: Input) -> bool {
        self.blocking && self.mapped.contains(&input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: Input = Input::Key(0x11);
    const P: Input = Input::Key(0x19);
    const CTRL: Input = Input::Key(0x1D);
    const SHIFT: Input = Input::Key(0x36);

    fn gate(blocking: bool) -> Gate {
        let mut gate = Gate::default();
        gate.configure(HashSet::from([W, F12, CTRL, SHIFT]), blocking);
        gate
    }

    #[test]
    fn mapped_keys_are_hidden_and_others_pass() {
        let mut gate = gate(true);
        assert_eq!(
            gate.press(W, false),
            Verdict {
                block: true,
                changed: true,
                stop: false
            }
        );
        assert_eq!(
            gate.press(W, false),
            Verdict {
                block: true,
                changed: false,
                stop: false
            }
        );
        assert_eq!(
            gate.release(W),
            Verdict {
                block: true,
                changed: true,
                stop: false
            }
        );
        assert!(!gate.press(P, false).block);
        assert!(!gate.release(P).block);
    }

    #[test]
    fn nothing_is_hidden_when_blocking_is_off() {
        let mut gate = gate(false);
        let verdict = gate.press(W, false);
        assert!(!verdict.block && verdict.changed);
        assert!(!gate.release(W).block);
    }

    #[test]
    fn typing_in_xboxkeys_still_works() {
        let mut gate = gate(true);
        let verdict = gate.press(W, true);
        assert!(!verdict.block && verdict.changed);
        // The window lost focus before the key came up.
        assert!(!gate.press(W, false).block);
        assert!(!gate.release(W).block);
    }

    #[test]
    fn a_change_of_settings_never_splits_a_press_from_its_release() {
        let mut gate = gate(true);
        gate.press(W, false);
        gate.configure(HashSet::new(), false);
        assert!(gate.press(W, false).block);
        assert!(gate.release(W).block);

        gate.press(P, false);
        gate.configure(HashSet::from([P]), true);
        assert!(!gate.press(P, false).block);
        assert!(!gate.release(P).block);
        assert!(gate.press(P, false).block);
    }

    #[test]
    fn a_key_held_before_the_start_is_released_normally() {
        let mut gate = gate(true);
        gate.restart([W]);
        assert_eq!(
            gate.press(W, false),
            Verdict {
                block: false,
                changed: false,
                stop: false
            }
        );
        assert!(!gate.release(W).block);
    }

    #[test]
    fn the_stop_shortcut_works_when_its_keys_are_mapped() {
        let mut gate = gate(true);
        assert!(gate.press(F12, false).block);
        gate.release(F12);
        assert!(gate.press(CTRL, false).block);
        assert!(!gate.press(F12, false).stop);
        gate.release(F12);
        gate.press(SHIFT, false);
        assert_eq!(
            gate.press(F12, false),
            Verdict {
                block: false,
                changed: true,
                stop: true
            }
        );
        assert!(!gate.release(F12).block);
    }

    #[test]
    fn a_recorded_key_is_hidden_until_released() {
        let mut gate = gate(false);
        gate.hide(P);
        assert!(gate.press(P, true).block);
        assert!(gate.release(P).block);
        assert!(!gate.press(P, true).block);
    }
}
