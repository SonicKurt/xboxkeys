//! Decides when a game turns the controllers on and off.

use std::time::{Duration, Instant};

use crate::platform::{Game, Platform, Running};

/// Some games close and open again while they start.
const CLOSED_AFTER: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Controllers {
    Off,
    /// The person turned them on.
    ByHand,
    For(Platform),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Start(Platform),
    Stop,
}

#[derive(Clone, Copy, Debug)]
struct Seen {
    game: Game,
    last: Instant,
}

impl Seen {
    fn is_closed(&self, now: Instant) -> bool {
        now.duration_since(self.last) >= CLOSED_AFTER
    }
}

#[derive(Debug, Default)]
pub struct Auto {
    /// The game that the controllers were turned on for.
    active: Option<Seen>,
    /// Games that must not turn the controllers on until they are opened again: the person
    /// stopped the controllers, already had them on, or they could not start.
    left_alone: Vec<Seen>,
}

impl Auto {
    /// Call this often. `running` has only the games that may turn the controllers on.
    pub fn step(
        &mut self,
        now: Instant,
        running: &Running,
        controllers: Controllers,
    ) -> Option<Action> {
        for seen in &mut self.left_alone {
            if running.games().any(|game| game == seen.game) {
                seen.last = now;
            }
        }
        self.left_alone.retain(|seen| !seen.is_closed(now));

        if let Some(active) = &mut self.active {
            let platform = active.game.platform();
            if controllers == Controllers::For(platform) {
                // Another game of the same platform uses the same players.
                if let Some(game) = running.games().find(|game| game.platform() == platform) {
                    *active = Seen { game, last: now };
                } else if active.is_closed(now) {
                    self.active = None;
                    return Some(Action::Stop);
                }
                return None;
            }
            // It may be between closing and opening again, and then it is not in `running`.
            self.left_alone.extend(self.active.take());
            self.leave_alone(now, running);
            return None;
        }

        if controllers != Controllers::Off {
            self.leave_alone(now, running);
            return None;
        }
        let game = running.games().find(|game| !self.is_left_alone(*game))?;
        self.active = Some(Seen { game, last: now });
        Some(Action::Start(game.platform()))
    }

    fn is_left_alone(&self, game: Game) -> bool {
        self.left_alone.iter().any(|seen| seen.game == game)
    }

    fn leave_alone(&mut self, now: Instant, running: &Running) {
        for game in running.games() {
            if !self.is_left_alone(game) {
                self.left_alone.push(Seen { game, last: now });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    const XEMU: Uuid = Uuid::from_u128(1);
    const PCSX2: Uuid = Uuid::from_u128(2);

    fn nothing() -> Running {
        Running::default()
    }

    fn steam(id: u32) -> Running {
        Running {
            steam: Some(id),
            ..nothing()
        }
    }

    fn programs(ids: &[Uuid]) -> Running {
        Running {
            programs: ids.to_vec(),
            ..nothing()
        }
    }

    /// Steam opened Xemu, and shows it as a game.
    fn both() -> Running {
        Running {
            steam: Some(1),
            ..programs(&[XEMU])
        }
    }

    /// Does what the app does, with a clock that the test moves.
    struct Desk {
        auto: Auto,
        now: Instant,
        controllers: Controllers,
        driver_works: bool,
    }

    impl Desk {
        fn new() -> Self {
            Self {
                auto: Auto::default(),
                now: Instant::now(),
                controllers: Controllers::Off,
                driver_works: true,
            }
        }

        fn run(&mut self, running: Running, seconds: u32) -> Controllers {
            for _ in 0..seconds * 4 {
                match self.auto.step(self.now, &running, self.controllers) {
                    Some(Action::Start(platform)) if self.driver_works => {
                        self.controllers = Controllers::For(platform);
                    }
                    Some(Action::Stop) => self.controllers = Controllers::Off,
                    _ => {}
                }
                self.now += Duration::from_millis(250);
            }
            self.controllers
        }
    }

    const FOR_STEAM: Controllers = Controllers::For(Platform::Steam);
    const FOR_XEMU: Controllers = Controllers::For(Platform::Program(XEMU));

    #[test]
    fn a_game_turns_the_controllers_on_and_off() {
        for (game, expected) in [(steam(1), FOR_STEAM), (programs(&[XEMU]), FOR_XEMU)] {
            let mut desk = Desk::new();
            assert_eq!(desk.run(nothing(), 5), Controllers::Off);
            assert_eq!(desk.run(game.clone(), 1), expected);
            assert_eq!(desk.run(game.clone(), 60), expected);
            assert_eq!(desk.run(nothing(), 2), expected);
            assert_eq!(desk.run(nothing(), 2), Controllers::Off);
            assert_eq!(desk.run(game.clone(), 1), expected);
        }
    }

    #[test]
    fn a_game_that_opens_again_at_once_keeps_the_controllers() {
        let mut desk = Desk::new();
        desk.run(steam(1), 1);
        for _ in 0..5 {
            assert_eq!(desk.run(nothing(), 2), FOR_STEAM);
            assert_eq!(desk.run(steam(1), 1), FOR_STEAM);
        }
        assert_eq!(desk.run(steam(2), 10), FOR_STEAM);
    }

    #[test]
    fn controllers_that_are_already_on_stay_as_they_are() {
        let mut desk = Desk::new();
        desk.controllers = Controllers::ByHand;
        assert_eq!(desk.run(steam(1), 10), Controllers::ByHand);
        assert_eq!(desk.run(nothing(), 10), Controllers::ByHand);

        desk.run(steam(1), 10);
        desk.controllers = Controllers::Off;
        assert_eq!(desk.run(steam(1), 10), Controllers::Off);
    }

    #[test]
    fn stopping_lasts_until_the_game_closes() {
        let mut desk = Desk::new();
        desk.run(steam(1), 5);
        desk.controllers = Controllers::Off;
        assert_eq!(desk.run(steam(1), 60), Controllers::Off);
        // This is only the launcher of the same game.
        assert_eq!(desk.run(nothing(), 2), Controllers::Off);
        assert_eq!(desk.run(steam(1), 60), Controllers::Off);

        assert_eq!(desk.run(nothing(), 4), Controllers::Off);
        assert_eq!(desk.run(steam(1), 1), FOR_STEAM);
    }

    #[test]
    fn stopping_while_the_game_opens_again_counts_too() {
        let mut desk = Desk::new();
        desk.run(steam(1), 5);
        desk.run(nothing(), 1);
        desk.controllers = Controllers::Off;
        desk.run(nothing(), 1);
        assert_eq!(desk.run(steam(1), 10), Controllers::Off);
    }

    #[test]
    fn another_game_works_after_stopping_the_first() {
        let mut desk = Desk::new();
        desk.run(steam(1), 5);
        desk.controllers = Controllers::Off;
        desk.run(steam(1), 5);
        assert_eq!(desk.run(steam(2), 1), FOR_STEAM);
    }

    #[test]
    fn starting_by_hand_during_the_game_takes_over() {
        let mut desk = Desk::new();
        desk.run(steam(1), 5);
        desk.controllers = Controllers::ByHand;
        assert_eq!(desk.run(steam(1), 5), Controllers::ByHand);
        assert_eq!(desk.run(nothing(), 10), Controllers::ByHand);
    }

    #[test]
    fn a_failed_start_is_tried_once_per_game() {
        let mut desk = Desk::new();
        desk.driver_works = false;
        desk.run(programs(&[XEMU]), 5);
        desk.driver_works = true;
        assert_eq!(desk.run(programs(&[XEMU]), 60), Controllers::Off);
        desk.run(nothing(), 4);
        assert_eq!(desk.run(programs(&[XEMU]), 1), FOR_XEMU);
    }

    #[test]
    fn a_program_wins_unless_steam_was_first() {
        let mut desk = Desk::new();
        assert_eq!(desk.run(both(), 5), FOR_XEMU);

        let mut desk = Desk::new();
        desk.run(steam(1), 5);
        assert_eq!(desk.run(both(), 5), FOR_STEAM);
        assert_eq!(desk.run(programs(&[XEMU]), 5), FOR_XEMU);
    }

    #[test]
    fn a_second_emulator_waits_for_the_first() {
        let mut desk = Desk::new();
        desk.run(programs(&[PCSX2]), 5);
        let for_pcsx2 = Controllers::For(Platform::Program(PCSX2));
        assert_eq!(desk.run(programs(&[XEMU, PCSX2]), 5), for_pcsx2);
        assert_eq!(desk.run(programs(&[XEMU]), 5), FOR_XEMU);
    }

    #[test]
    fn stopping_xemu_from_steam_does_not_start_steam() {
        let mut desk = Desk::new();
        desk.run(both(), 5);
        desk.controllers = Controllers::Off;
        assert_eq!(desk.run(both(), 60), Controllers::Off);
    }
}
