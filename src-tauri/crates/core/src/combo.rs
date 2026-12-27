//! Inputs that do something only while they are held together.

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::input::{ESCAPE, Input, UnknownInput};
use crate::profile::{Control, Profile};

/// Two fingers never press at exactly the same time. An input that may become part of a larger
/// combination waits this long for the rest. Longer would feel slow.
const WAIT: Duration = Duration::from_millis(40);
/// A press that had to wait lasts at least this long, or a game could miss a quick tap.
const SHORTEST: Duration = Duration::from_millis(50);

/// One input, or several that must be held together. It is stored as text, such as `key:30` or
/// `key:30+key:31`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Combo(Vec<Input>);

impl Combo {
    /// The order does not matter. Gives nothing without any input.
    pub fn new(mut inputs: Vec<Input>) -> Option<Self> {
        inputs.sort_unstable();
        inputs.dedup();
        (!inputs.is_empty()).then_some(Self(inputs))
    }

    pub fn inputs(&self) -> &[Input] {
        &self.0
    }

    /// Whether this has all inputs of the other one, and more.
    fn is_larger_than(&self, other: &Self) -> bool {
        self.0.len() > other.0.len() && other.0.iter().all(|input| self.0.contains(input))
    }
}

impl From<Input> for Combo {
    fn from(input: Input) -> Self {
        Self(vec![input])
    }
}

impl fmt::Display for Combo {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, input) in self.0.iter().enumerate() {
            if index > 0 {
                formatter.write_str("+")?;
            }
            input.fmt(formatter)?;
        }
        Ok(())
    }
}

impl From<Combo> for String {
    fn from(combo: Combo) -> Self {
        combo.to_string()
    }
}

impl FromStr for Combo {
    type Err = UnknownInput;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // Even an empty text has one part, which is then refused.
        let inputs = text.split('+').map(str::parse).collect::<Result<_, _>>()?;
        Ok(Self::new(inputs).expect("there is at least one input"))
    }
}

impl TryFrom<String> for Combo {
    type Error = UnknownInput;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

/// Listens to what a person presses together, until they let go of the first input.
#[derive(Debug, Default)]
pub struct Recorder {
    pressed: Vec<Input>,
}

impl Recorder {
    /// Gives the result once it is complete.
    pub fn press(&mut self, input: Input) -> Option<Combo> {
        self.pressed.push(input);
        // The wheel has no release, and Esc cancels.
        let is_last = input == ESCAPE || matches!(input, Input::Wheel(_));
        if is_last { self.finish() } else { None }
    }

    /// Gives the result once it is complete. An input that was held before does not count.
    pub fn release(&mut self, input: Input) -> Option<Combo> {
        if self.pressed.contains(&input) {
            self.finish()
        } else {
            None
        }
    }

    fn finish(&mut self) -> Option<Combo> {
        Combo::new(std::mem::take(&mut self.pressed))
    }
}

#[derive(Clone, Copy, Debug)]
struct Waiting {
    since: Duration,
    shown_at: Option<Duration>,
}

/// Decides which combinations of one player count, and remembers what that needs.
///
/// A larger combination replaces the smaller ones inside it. When one of its inputs is released,
/// the rest do nothing on their own until they are pressed again.
#[derive(Debug, Default)]
pub struct Combos {
    /// For each held input, the size of the largest combination it was part of.
    used: HashMap<Input, usize>,
    /// Held combinations that a larger one could replace.
    waiting: HashMap<Combo, Waiting>,
    /// Combinations that were released very soon, and until when they still count.
    tapped: HashMap<Combo, Duration>,
    on: Vec<Combo>,
}

impl Combos {
    /// Looks at the held inputs again. `now` is a time that only goes forward.
    pub fn update(&mut self, profile: &Profile, is_held: impl Fn(Input) -> bool, now: Duration) {
        let all = || profile.bindings.values().flatten();
        let held: Vec<&Combo> = all()
            .filter(|combo| combo.0.iter().all(|input| is_held(*input)))
            .collect();

        self.used.retain(|input, _| is_held(*input));
        for combo in &held {
            for input in &combo.0 {
                let size = self.used.entry(*input).or_default();
                *size = combo.0.len().max(*size);
            }
        }

        self.tapped.retain(|_, until| now < *until);
        for (combo, waiting) in self.waiting.extract_if(|combo, _| !held.contains(&combo)) {
            let until = waiting.shown_at.unwrap_or(now) + SHORTEST;
            if now < until {
                self.tapped.insert(combo, until);
            }
        }

        self.on = self.tapped.keys().cloned().collect();
        for combo in held {
            let is_replaced = combo.0.iter().all(|it| self.used[it] > combo.0.len());
            if is_replaced {
                self.waiting.remove(combo);
                continue;
            }
            if all().any(|other| other.is_larger_than(combo)) {
                let waiting = self.waiting.entry(combo.clone()).or_insert(Waiting {
                    since: now,
                    shown_at: None,
                });
                if now.saturating_sub(waiting.since) < WAIT {
                    continue;
                }
                waiting.shown_at.get_or_insert(now);
            }
            self.on.push(combo.clone());
        }
    }

    pub fn is_on(&self, profile: &Profile, control: Control) -> bool {
        let combos = profile.bindings.get(&control);
        combos.is_some_and(|combos| combos.iter().any(|combo| self.on.contains(combo)))
    }

    /// Whether `update` can give something else later, without another press or release.
    pub fn is_busy(&self) -> bool {
        !self.tapped.is_empty() || self.waiting.values().any(|it| it.shown_at.is_none())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::input::WheelDirection;
    use crate::profile::Bindings;

    const X: Input = Input::Key(1 + 0x10);
    const Y: Input = Input::Key(2 + 0x10);
    const B: Input = Input::Key(3 + 0x10);
    const WHEEL: Input = Input::Wheel(WheelDirection::Up);

    fn combo(inputs: &[Input]) -> Combo {
        Combo::new(inputs.to_vec()).unwrap()
    }

    /// A stick with too few buttons: X+Y is LB, and X+Y+B is LT.
    struct Stick {
        profile: Profile,
        combos: Combos,
        held: HashSet<Input>,
        now: u64,
    }

    impl Stick {
        fn new() -> Self {
            let bindings = Bindings::from([
                (Control::X, vec![X.into()]),
                (Control::Y, vec![Y.into()]),
                (Control::B, vec![B.into()]),
                (Control::LeftBumper, vec![combo(&[X, Y])]),
                (Control::LeftTrigger, vec![combo(&[X, Y, B])]),
            ]);
            let mut stick = Self {
                profile: Profile::new("Stick", bindings),
                combos: Combos::default(),
                held: HashSet::new(),
                now: 0,
            };
            stick.wait(1);
            stick
        }

        fn update(&mut self) -> Vec<Control> {
            let now = Duration::from_millis(self.now);
            let held = &self.held;
            self.combos
                .update(&self.profile, |input| held.contains(&input), now);
            let controls = self.profile.bindings.keys().copied();
            controls
                .filter(|control| self.combos.is_on(&self.profile, *control))
                .collect()
        }

        fn press(&mut self, input: Input) -> Vec<Control> {
            self.held.insert(input);
            self.update()
        }

        fn release(&mut self, input: Input) -> Vec<Control> {
            self.held.remove(&input);
            self.update()
        }

        /// Gives everything that was on during this time.
        fn wait(&mut self, milliseconds: u64) -> HashSet<Control> {
            let mut on = HashSet::new();
            for _ in 0..milliseconds {
                self.now += 1;
                on.extend(self.update());
            }
            on
        }
    }

    #[test]
    fn text_form_round_trips() {
        for (text, expected) in [
            ("key:30", combo(&[Input::Key(30)])),
            ("key:30+key:31", combo(&[Input::Key(31), Input::Key(30)])),
            ("key:29+wheel:up", combo(&[WHEEL, Input::Key(29)])),
        ] {
            let parsed: Combo = text.parse().unwrap();
            assert_eq!(parsed, expected);
            assert_eq!(parsed.to_string(), text);
        }
        assert_eq!(
            "key:2+key:1+key:2".parse(),
            Ok(combo(&["key:1", "key:2"].map(|it| it.parse().unwrap())))
        );
        for text in ["", "+", "key:1+", "key:1+pad:2"] {
            assert!(text.parse::<Combo>().is_err(), "{text}");
        }
    }

    #[test]
    fn a_combination_replaces_its_parts() {
        let mut stick = Stick::new();
        assert!(stick.press(X).is_empty());
        assert!(stick.wait(30).is_empty());
        stick.press(Y);
        assert_eq!(stick.wait(500), HashSet::from([Control::LeftBumper]));
        assert!(!stick.combos.is_busy());
    }

    #[test]
    fn the_largest_combination_wins() {
        let mut stick = Stick::new();
        for input in [B, X, Y] {
            stick.press(input);
            assert!(!stick.wait(10).contains(&Control::LeftBumper));
        }
        assert_eq!(stick.wait(500), HashSet::from([Control::LeftTrigger]));
    }

    #[test]
    fn what_is_left_of_a_combination_does_nothing() {
        let mut stick = Stick::new();
        stick.press(X);
        stick.press(Y);
        stick.wait(100);
        assert!(stick.release(Y).is_empty());
        assert!(stick.wait(500).is_empty());
        // It still works as a part, and on its own after a new press.
        stick.press(Y);
        assert_eq!(stick.wait(100), HashSet::from([Control::LeftBumper]));
        stick.release(X);
        stick.release(Y);
        assert!(stick.wait(100).is_empty());
        stick.press(X);
        assert_eq!(stick.wait(100), HashSet::from([Control::X]));
    }

    #[test]
    fn a_single_press_comes_after_a_short_wait() {
        let mut stick = Stick::new();
        assert!(stick.press(X).is_empty());
        assert!(stick.combos.is_busy());
        assert!(stick.wait(39).is_empty());
        assert_eq!(stick.wait(1), HashSet::from([Control::X]));
        assert!(!stick.combos.is_busy());
        stick.wait(500);
        assert!(stick.release(X).is_empty());
    }

    #[test]
    fn a_late_second_press_still_makes_the_combination() {
        let mut stick = Stick::new();
        stick.press(X);
        assert_eq!(stick.wait(200), HashSet::from([Control::X]));
        assert!(!stick.press(Y).contains(&Control::X));
        assert_eq!(stick.wait(100), HashSet::from([Control::LeftBumper]));
    }

    #[test]
    fn a_quick_tap_is_never_lost() {
        for held_for in [1, 20, 39, 40, 45, 80] {
            let mut stick = Stick::new();
            stick.press(X);
            stick.wait(held_for);
            let mut on = stick.release(X).len();
            for _ in 0..200 {
                on += stick.wait(1).len();
            }
            let on = on as u64 + held_for.saturating_sub(40);
            assert!((49..=52).contains(&on), "{on} after {held_for}");
            assert!(!stick.combos.is_busy());
        }
    }

    #[test]
    fn keys_without_a_combination_act_at_once() {
        let mut stick = Stick::new();
        stick.profile.bindings.remove(&Control::LeftBumper);
        stick.profile.bindings.remove(&Control::LeftTrigger);
        assert_eq!(stick.press(X), [Control::X]);
        assert_eq!(stick.press(Y), [Control::X, Control::Y]);
        assert_eq!(stick.release(X), [Control::Y]);
        assert!(stick.release(Y).is_empty());
        assert!(!stick.combos.is_busy());
    }

    #[test]
    fn a_combination_works_next_to_other_keys() {
        let mut stick = Stick::new();
        let up = Input::Key(0x48);
        stick
            .profile
            .bindings
            .insert(Control::DpadUp, vec![up.into()]);
        assert_eq!(stick.press(up), [Control::DpadUp]);
        stick.press(X);
        assert_eq!(stick.wait(20), HashSet::from([Control::DpadUp]));
        stick.press(Y);
        let both = HashSet::from([Control::DpadUp, Control::LeftBumper]);
        assert_eq!(stick.wait(100), both);
    }

    #[test]
    fn the_recorder_ends_with_the_first_release() {
        let mut recorder = Recorder::default();
        // Shift was held to add a second key.
        assert_eq!(recorder.release(Input::Key(0x2A)), None);
        assert_eq!(recorder.press(Y), None);
        assert_eq!(recorder.press(X), None);
        assert_eq!(recorder.release(Y), Some(combo(&[X, Y])));

        assert_eq!(recorder.press(X), None);
        assert_eq!(recorder.release(X), Some(X.into()));
        assert_eq!(recorder.press(X), None);
        assert_eq!(recorder.press(WHEEL), Some(combo(&[X, WHEEL])));
        assert_eq!(recorder.press(ESCAPE), Some(ESCAPE.into()));
    }
}
