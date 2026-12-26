//! Decides when a game turns the controllers on and off.

use std::time::{Duration, Instant};

use crate::platform::{Game, Platform, Process, Running};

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

#[derive(Debug)]
struct LeftAlone {
    game: Game,
    /// What Windows listed for it at the last look. Steam says nothing about processes.
    processes: Vec<Process>,
}

impl LeftAlone {
    fn new(game: Game, running: &Running) -> Self {
        Self {
            game,
            processes: running.processes(game).to_vec(),
        }
    }

    /// Whether this is still the same opening of the game. It may be opened again so fast that
    /// no look finds it closed, or while its last process is still closing.
    fn is_still_open(&self, running: &Running) -> bool {
        let now = running.processes(self.game);
        let was_open = |id| self.processes.iter().any(|it| it.id == id);
        let is_open = |id| now.iter().any(|it| it.id == id);
        // A process that the game opened itself, such as a helper, belongs to the same opening.
        let is_opened_again = now
            .iter()
            .any(|it| !was_open(it.id) && !was_open(it.parent) && !is_open(it.parent));
        running.games().any(|game| game == self.game) && !is_opened_again
    }
}

#[derive(Debug, Default)]
pub struct Auto {
    /// The game that the controllers were turned on for.
    active: Option<Seen>,
    /// Games that must not turn the controllers on until they are opened again: the person
    /// stopped the controllers, already had them on, or they could not start.
    left_alone: Vec<LeftAlone>,
}

impl Auto {
    /// Call this often. `running` has only the games that may turn the controllers on.
    pub fn step(
        &mut self,
        now: Instant,
        running: &Running,
        controllers: Controllers,
    ) -> Option<Action> {
        self.left_alone.retain(|it| it.is_still_open(running));
        for it in &mut self.left_alone {
            *it = LeftAlone::new(it.game, running);
        }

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
            self.active = None;
            self.leave_alone(running);
            return None;
        }

        if controllers != Controllers::Off {
            self.leave_alone(running);
            return None;
        }
        let game = running.games().find(|game| !self.is_left_alone(*game))?;
        self.active = Some(Seen { game, last: now });
        Some(Action::Start(game.platform()))
    }

    fn is_left_alone(&self, game: Game) -> bool {
        self.left_alone.iter().any(|it| it.game == game)
    }

    fn leave_alone(&mut self, running: &Running) {
        for game in running.games() {
            if !self.is_left_alone(game) {
                self.left_alone.push(LeftAlone::new(game, running));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::platform::RunningProgram;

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
        let programs = ids.iter().map(|id| RunningProgram {
            id: *id,
            processes: vec![Process { id: 10, parent: 1 }],
        });
        Running {
            programs: programs.collect(),
            ..nothing()
        }
    }

    /// Xemu with these processes, each with the one that opened it.
    fn xemu(processes: &[(u32, u32)]) -> Running {
        let processes = processes.iter().map(|&(id, parent)| Process { id, parent });
        Running {
            programs: vec![RunningProgram {
                id: XEMU,
                processes: processes.collect(),
            }],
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
        for seconds_closed in [1, 2, 10] {
            desk.controllers = Controllers::Off;
            assert_eq!(desk.run(steam(1), 60), Controllers::Off);
            assert_eq!(desk.run(nothing(), seconds_closed), Controllers::Off);
            assert_eq!(desk.run(steam(1), 5), FOR_STEAM);
        }
    }

    #[test]
    fn stopping_after_the_game_closed_does_not_count_for_the_next_time() {
        let mut desk = Desk::new();
        desk.run(steam(1), 5);
        desk.run(nothing(), 1);
        desk.controllers = Controllers::Off;
        assert_eq!(desk.run(nothing(), 1), Controllers::Off);
        assert_eq!(desk.run(steam(1), 1), FOR_STEAM);
    }

    #[test]
    fn a_program_that_opens_again_unnoticed_turns_the_controllers_on() {
        // The second time, the last process is still closing.
        for again in [xemu(&[(20, 1)]), xemu(&[(10, 1), (20, 1)])] {
            let mut desk = Desk::new();
            desk.run(xemu(&[(10, 1)]), 5);
            desk.controllers = Controllers::Off;
            assert_eq!(desk.run(xemu(&[(10, 1)]), 60), Controllers::Off);
            assert_eq!(desk.run(again.clone(), 1), FOR_XEMU);

            desk.controllers = Controllers::Off;
            assert_eq!(desk.run(again, 60), Controllers::Off);
        }
    }

    #[test]
    fn processes_that_a_program_opens_itself_change_nothing() {
        let mut desk = Desk::new();
        desk.run(xemu(&[(10, 1)]), 5);
        desk.controllers = Controllers::Off;
        for same in [
            xemu(&[(10, 1)]),
            // The list has no fixed order.
            xemu(&[(12, 11), (11, 10), (10, 1)]),
            xemu(&[(13, 10), (10, 1)]),
            // It replaces itself, for example to use new settings.
            xemu(&[(14, 10)]),
            // Only a helper is left while it closes.
            xemu(&[(15, 14), (14, 10)]),
            xemu(&[(15, 14)]),
            nothing(),
        ] {
            assert_eq!(desk.run(same, 1), Controllers::Off);
        }
        assert_eq!(desk.run(xemu(&[(20, 1)]), 1), FOR_XEMU);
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
