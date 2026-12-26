//! Turns wheel notches into button presses that a game has time to see.

use std::time::Duration;

const DOWN: Duration = Duration::from_millis(50);
const UP: Duration = Duration::from_millis(30);
/// More notches than this would go on pressing long after the wheel stopped.
const MOST_WAITING: u8 = 4;
/// What Windows reports for one notch. Smooth wheels send smaller parts of it.
const NOTCH: i32 = 120;

/// One direction of the wheel.
#[derive(Clone, Copy, Debug, Default)]
pub struct WheelPulse {
    partial: i32,
    waiting: u8,
    started: Option<Duration>,
}

impl WheelPulse {
    pub fn turn(&mut self, amount: i32) {
        self.partial += amount;
        let notches = self.partial / NOTCH;
        self.partial %= NOTCH;
        let notches = u8::try_from(notches).unwrap_or(MOST_WAITING);
        self.waiting = self.waiting.saturating_add(notches).min(MOST_WAITING);
    }

    /// Whether the button is down at `now`, a time that only goes forward.
    pub fn is_down(&mut self, now: Duration) -> bool {
        if self
            .started
            .is_some_and(|started| now.saturating_sub(started) >= DOWN + UP)
        {
            self.started = None;
        }
        if self.started.is_none() && self.waiting > 0 {
            self.waiting -= 1;
            self.started = Some(now);
        }
        self.started
            .is_some_and(|started| now.saturating_sub(started) < DOWN)
    }

    /// Whether `is_down` will change without another turn of the wheel.
    pub fn is_busy(&self) -> bool {
        self.waiting > 0 || self.started.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn presses(wheel: &mut WheelPulse) -> usize {
        let states: Vec<bool> = (0..1000)
            .map(|ms| wheel.is_down(Duration::from_millis(ms)))
            .collect();
        states.windows(2).filter(|pair| !pair[0] && pair[1]).count() + usize::from(states[0])
    }

    #[test]
    fn each_notch_is_one_press() {
        let mut wheel = WheelPulse::default();
        wheel.turn(NOTCH);
        wheel.turn(NOTCH);
        assert!(wheel.is_busy());
        assert_eq!(presses(&mut wheel), 2);
        assert!(!wheel.is_busy());
    }

    #[test]
    fn small_steps_add_up() {
        let mut wheel = WheelPulse::default();
        wheel.turn(60);
        assert!(!wheel.is_busy());
        wheel.turn(60);
        assert_eq!(presses(&mut wheel), 1);
    }

    #[test]
    fn a_fast_spin_does_not_pile_up() {
        let mut wheel = WheelPulse::default();
        wheel.turn(NOTCH * 1000);
        assert_eq!(presses(&mut wheel), usize::from(MOST_WAITING));
    }
}
