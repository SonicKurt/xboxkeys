//! Decides what to tell a person who is in a game and cannot see the window, and for how long.

use std::mem;
use std::time::{Duration, Instant};

use crate::PLAYERS;

const SHORT: Duration = Duration::from_secs(3);
/// For a reason, which takes longer to read.
const LONG: Duration = Duration::from_secs(6);
const FADE_IN: Duration = Duration::from_millis(150);
const FADE_OUT: Duration = Duration::from_millis(300);
/// How long a game may take to appear after it turned the controllers on.
const GAME_OPENS_WITHIN: Duration = Duration::from_secs(20);

const FRAME: Duration = Duration::from_millis(16);
const LOOK_EVERY: Duration = Duration::from_millis(250);
const IDLE: Duration = Duration::from_secs(3600);

/// Players count from 0 here, and from 1 in the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    /// Everybody whose controller games can see now.
    Online {
        players: Vec<usize>,
        /// A game turned the controllers on, and not a person.
        for_game: bool,
    },
    Switched {
        player: usize,
        is_dpad: bool,
    },
    Off,
    /// The controllers are off because of this problem.
    Failed(String),
}

impl Message {
    pub fn title(&self) -> String {
        match self {
            Self::Online { .. } => "Controllers online".to_owned(),
            Self::Switched { player, .. } => player_name(*player),
            Self::Off | Self::Failed(_) => "Controllers off".to_owned(),
        }
    }

    /// May be empty.
    pub fn text(&self) -> String {
        match self {
            Self::Online { players, .. } => {
                let names: Vec<String> = players.iter().copied().map(player_name).collect();
                names.join(", ")
            }
            Self::Switched { is_dpad: true, .. } => "Left stick is now the D-pad".to_owned(),
            Self::Switched { is_dpad: false, .. } => "Left stick is a stick again".to_owned(),
            Self::Off => String::new(),
            Self::Failed(reason) => reason.clone(),
        }
    }

    fn duration(&self) -> Duration {
        match self {
            Self::Failed(_) => LONG,
            _ => SHORT,
        }
    }
}

fn player_name(player: usize) -> String {
    format!("Player {}", player + 1)
}

/// Finds what is new in the status of the controllers.
#[derive(Debug, Default)]
pub struct Announcer {
    running: bool,
    online: [bool; PLAYERS],
}

impl Announcer {
    /// `slots` has the XInput place of each player. Windows chooses them one after the other.
    pub fn status(
        &mut self,
        running: bool,
        slots: &[Option<u32>; PLAYERS],
        error: Option<&str>,
        for_game: bool,
    ) -> Option<Message> {
        let online = slots.map(|slot| slot.is_some());
        let was_running = mem::replace(&mut self.running, running);
        let was_online = mem::replace(&mut self.online, online);
        if let Some(error) = error {
            return Some(Message::Failed(error.to_owned()));
        }
        if !running {
            return was_running.then_some(Message::Off);
        }
        let is_new = (0..PLAYERS).any(|player| online[player] && !was_online[player]);
        is_new.then(|| Message::Online {
            players: (0..PLAYERS).filter(|player| online[*player]).collect(),
            for_game,
        })
    }
}

/// What is in front on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scene {
    pub window: isize,
    pub is_fullscreen: bool,
}

#[derive(Debug)]
struct Shown {
    message: Message,
    since: Instant,
    /// Not if it took the place of another message.
    fades_in: bool,
}

impl Shown {
    /// From 0 to 1, or nothing when its time is over.
    fn opacity(&self, now: Instant) -> Option<f32> {
        let age = now.duration_since(self.since);
        let left = self.message.duration().checked_sub(age)?;
        let part = |time: Duration, whole: Duration| time.as_secs_f32() / whole.as_secs_f32();
        let fade_in = if self.fades_in {
            part(age, FADE_IN)
        } else {
            1.0
        };
        Some(fade_in.min(part(left, FADE_OUT)).min(1.0))
    }
}

/// A message that came before the game had a window, and that its window may have covered.
#[derive(Debug)]
struct Again {
    message: Message,
    scene: Scene,
    since: Instant,
    looked: Instant,
}

/// Keeps track of the message on the screen.
#[derive(Debug, Default)]
pub struct Display {
    shown: Option<Shown>,
    again: Option<Again>,
}

impl Display {
    /// Takes the place of an earlier message.
    pub fn show(&mut self, now: Instant, message: Message, look: impl FnOnce() -> Scene) {
        match &message {
            Message::Online { for_game: true, .. } => {
                self.again = Some(Again {
                    message: message.clone(),
                    scene: look(),
                    since: now,
                    looked: now,
                });
            }
            Message::Switched { .. } => {}
            Message::Online { .. } | Message::Off | Message::Failed(_) => self.again = None,
        }
        self.put(now, message);
    }

    fn put(&mut self, now: Instant, message: Message) {
        let fades_in = self.shown.is_none();
        self.shown = Some(Shown {
            message,
            since: now,
            fades_in,
        });
    }

    /// Gives what must be on the screen now, and its opacity from 0 to 1.
    pub fn step(&mut self, now: Instant, look: impl FnOnce() -> Scene) -> Option<(&Message, f32)> {
        if let Some(again) = &mut self.again {
            if now.duration_since(again.since) >= GAME_OPENS_WITHIN {
                self.again = None;
            } else if now.duration_since(again.looked) >= LOOK_EVERY {
                again.looked = now;
                let scene = look();
                if scene.is_fullscreen && scene != again.scene {
                    let message = again.message.clone();
                    self.again = None;
                    self.put(now, message);
                }
            }
        }
        let opacity = self.shown.as_ref().and_then(|shown| shown.opacity(now));
        if opacity.is_none() {
            self.shown = None;
        }
        Some((&self.shown.as_ref()?.message, opacity?))
    }

    /// How long nothing changes without a new message.
    pub fn next_wait(&self) -> Duration {
        if self.shown.is_some() {
            FRAME
        } else if self.again.is_some() {
            LOOK_EVERY
        } else {
            IDLE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOBODY: [Option<u32>; PLAYERS] = [None; PLAYERS];
    const DESKTOP: Scene = Scene {
        window: 1,
        is_fullscreen: false,
    };
    const GAME: Scene = Scene {
        window: 2,
        is_fullscreen: true,
    };

    fn online(players: &[usize], for_game: bool) -> Message {
        Message::Online {
            players: players.to_vec(),
            for_game,
        }
    }

    fn seconds(seconds: f32) -> Duration {
        Duration::from_secs_f32(seconds)
    }

    #[test]
    fn each_new_controller_lists_everybody_who_is_online() {
        let mut announcer = Announcer::default();
        let mut on = |slots| announcer.status(true, &slots, None, false);
        assert_eq!(on(NOBODY), None);
        assert_eq!(on([Some(0), None, None, None]), Some(online(&[0], false)));
        let three = [Some(0), None, Some(1), Some(2)];
        assert_eq!(on(three), Some(online(&[0, 2, 3], false)));
        // The status also arrives when a profile changes.
        assert_eq!(on(three), None);
        // One player less is nothing new, but the same player again is.
        assert_eq!(on([Some(0), None, None, Some(2)]), None);
        assert_eq!(on(three), Some(online(&[0, 2, 3], false)));
    }

    #[test]
    fn off_is_told_once_and_only_after_on() {
        let mut announcer = Announcer::default();
        assert_eq!(announcer.status(false, &NOBODY, None, false), None);
        let slots = [Some(0), None, None, None];
        for _ in 0..2 {
            let message = announcer.status(true, &slots, None, true);
            assert_eq!(message, Some(online(&[0], true)));
            let message = announcer.status(false, &NOBODY, None, false);
            assert_eq!(message, Some(Message::Off));
            assert_eq!(announcer.status(false, &NOBODY, None, false), None);
        }
    }

    #[test]
    fn problems_are_told_at_the_start_and_later() {
        let mut announcer = Announcer::default();
        let failed = Some(Message::Failed("No driver.".to_owned()));
        // Each attempt fails on its own.
        for _ in 0..2 {
            let message = announcer.status(false, &NOBODY, Some("No driver."), false);
            assert_eq!(message, failed);
        }
        announcer.status(true, &NOBODY, None, false);
        let message = announcer.status(false, &NOBODY, Some("No driver."), false);
        assert_eq!(message, failed);
        assert_eq!(announcer.status(false, &NOBODY, None, false), None);
    }

    #[test]
    fn the_texts_name_the_players() {
        let message = online(&[0, 3], false);
        assert_eq!(message.title(), "Controllers online");
        assert_eq!(message.text(), "Player 1, Player 4");
        let switched = |is_dpad| Message::Switched { player: 1, is_dpad };
        assert_eq!(switched(true).title(), "Player 2");
        assert_eq!(switched(true).text(), "Left stick is now the D-pad");
        assert_eq!(switched(false).text(), "Left stick is a stick again");
        let failed = Message::Failed("No driver.".to_owned());
        assert_eq!(
            (failed.title(), failed.text()),
            (Message::Off.title(), "No driver.".to_owned())
        );
    }

    /// The message on the screen `after` seconds, without a game.
    fn at(display: &mut Display, start: Instant, after: f32) -> Option<(Message, f32)> {
        let shown = display.step(start + seconds(after), || DESKTOP);
        shown.map(|(message, opacity)| (message.clone(), opacity))
    }

    #[test]
    fn a_message_fades_in_stays_and_goes() {
        let start = Instant::now();
        let mut display = Display::default();
        assert_eq!(at(&mut display, start, 0.0), None);
        assert_eq!(display.next_wait(), IDLE);

        display.show(start, Message::Off, || DESKTOP);
        assert_eq!(display.next_wait(), FRAME);
        let mut opacity = |after| at(&mut display, start, after).map(|(_, opacity)| opacity);
        assert_eq!(opacity(0.0), Some(0.0));
        assert!((0.3..0.7).contains(&opacity(0.075).unwrap()));
        assert_eq!(opacity(1.5), Some(1.0));
        assert!((0.3..0.7).contains(&opacity(2.85).unwrap()));
        assert_eq!(opacity(3.1), None);
        assert_eq!(display.next_wait(), IDLE);
    }

    #[test]
    fn a_new_message_takes_the_place_of_the_old_one_at_once() {
        let start = Instant::now();
        let mut display = Display::default();
        display.show(start, online(&[0], false), || DESKTOP);
        at(&mut display, start, 1.0);
        let failed = Message::Failed("No driver.".to_owned());
        display.show(start + seconds(1.0), failed.clone(), || DESKTOP);
        assert_eq!(at(&mut display, start, 1.0), Some((failed.clone(), 1.0)));
        // A reason stays longer.
        assert_eq!(at(&mut display, start, 6.0), Some((failed, 1.0)));
        assert_eq!(at(&mut display, start, 7.1), None);
    }

    /// Shows a message over `before`, and gives how often it is on the screen when the game
    /// appears after `opens` seconds.
    fn times_shown(message: Message, before: Scene, opens: f32) -> usize {
        let start = Instant::now();
        let mut display = Display::default();
        display.show(start, message, || before);
        let (mut times, mut was_shown) = (0, false);
        for tenth in 0..400 {
            let after = tenth as f32 / 10.0;
            let scene = if after < opens { before } else { GAME };
            let is_shown = display.step(start + seconds(after), || scene).is_some();
            times += usize::from(is_shown && !was_shown);
            was_shown = is_shown;
        }
        times
    }

    #[test]
    fn a_game_that_is_still_opening_gets_the_message_again() {
        let for_game = || online(&[0], true);
        assert_eq!(times_shown(for_game(), DESKTOP, 8.0), 2);
        // A frontend fills the screen too.
        let frontend = Scene { window: 3, ..GAME };
        assert_eq!(times_shown(for_game(), frontend, 8.0), 2);
        assert_eq!(times_shown(for_game(), GAME, 0.0), 1);
        assert_eq!(times_shown(for_game(), DESKTOP, 25.0), 1);
        assert_eq!(times_shown(online(&[0], false), DESKTOP, 8.0), 1);
    }

    #[test]
    fn a_game_that_opens_during_the_message_makes_it_last() {
        let start = Instant::now();
        let mut display = Display::default();
        display.show(start, online(&[0], true), || DESKTOP);
        display.step(start + seconds(2.0), || GAME);
        assert_eq!(at(&mut display, start, 4.0).unwrap().1, 1.0);
        assert_eq!(at(&mut display, start, 5.1), None);
    }

    #[test]
    fn nothing_comes_again_after_the_controllers_are_off() {
        let start = Instant::now();
        let again = |message| {
            let mut display = Display::default();
            display.show(start, online(&[0], true), || DESKTOP);
            display.show(start + seconds(1.0), message, || DESKTOP);
            assert_eq!(at(&mut display, start, 9.0), None);
            display.step(start + seconds(10.0), || GAME).is_some()
        };
        assert!(!again(Message::Off));
        assert!(!again(Message::Failed("No driver.".to_owned())));
        let switched = Message::Switched {
            player: 0,
            is_dpad: true,
        };
        assert!(again(switched));
    }
}
