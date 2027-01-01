//! Turns held keys and mouse movement into the state of a controller.

use std::time::Duration;

use serde::Serialize;

use crate::combo::Combos;
use crate::input::Input;
use crate::profile::{Control, MouseStick, Profile};

/// The buttons of XInput, one bit each.
const BUTTONS: [(Control, u16); 15] = [
    (Control::DpadUp, 0x0001),
    (Control::DpadDown, 0x0002),
    (Control::DpadLeft, 0x0004),
    (Control::DpadRight, 0x0008),
    (Control::Start, 0x0010),
    (Control::Back, 0x0020),
    (Control::LeftThumb, 0x0040),
    (Control::RightThumb, 0x0080),
    (Control::LeftBumper, 0x0100),
    (Control::RightBumper, 0x0200),
    (Control::Guide, 0x0400),
    (Control::A, 0x1000),
    (Control::B, 0x2000),
    (Control::X, 0x4000),
    (Control::Y, 0x8000),
];

const LEFT_STICK: [Control; 4] = [
    Control::LeftStickUp,
    Control::LeftStickDown,
    Control::LeftStickLeft,
    Control::LeftStickRight,
];
const RIGHT_STICK: [Control; 4] = [
    Control::RightStickUp,
    Control::RightStickDown,
    Control::RightStickLeft,
    Control::RightStickRight,
];

/// The values that XInput reports. Up and right are positive.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PadState {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub left_x: i16,
    pub left_y: i16,
    pub right_x: i16,
    pub right_y: i16,
}

/// How fast the mouse moves, in counts per second. Down is positive, as Windows reports it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MouseSpeed {
    x: f32,
    y: f32,
}

impl MouseSpeed {
    /// Long enough to hide the gaps between reports of the mouse, too short to feel.
    const SMOOTHING: f32 = 0.02;

    /// Adds the movement of the last `elapsed` time.
    pub fn advance(&mut self, dx: i32, dy: i32, elapsed: Duration) {
        let seconds = elapsed.as_secs_f32();
        if seconds <= 0.0 {
            return;
        }
        let keep = (-seconds / Self::SMOOTHING).exp();
        self.x = self.x * keep + dx as f32 / seconds * (1.0 - keep);
        self.y = self.y * keep + dy as f32 / seconds * (1.0 - keep);
    }

    /// The push on a stick, from -1 to 1 on each axis.
    fn push(self, profile: &Profile) -> (f32, f32) {
        /// Below this the mouse counts as still.
        const STILL: f32 = 0.02;

        let tuning = &profile.tuning;
        let full_speed = 100_000.0 / f32::from(tuning.mouse_sensitivity.max(1));
        let (x, y) = (self.x / full_speed, -self.y / full_speed);
        let y = if tuning.mouse_invert_y { -y } else { y };
        let length = x.hypot(y);
        if length < STILL {
            return (0.0, 0.0);
        }
        let deadzone = f32::from(tuning.mouse_deadzone) / 100.0;
        let scale = (deadzone + (1.0 - deadzone) * length.min(1.0)) / length;
        (x * scale, y * scale)
    }
}

/// Keeps what the controller of one player depends on besides the keys that are held now.
#[derive(Debug, Default)]
pub struct Mapper {
    combos: Combos,
    stick_is_dpad: bool,
    switch_was_on: bool,
}

impl Mapper {
    /// `now` is a time that only goes forward.
    pub fn update(
        &mut self,
        profile: &Profile,
        is_held: impl Fn(Input) -> bool,
        mouse: MouseSpeed,
        now: Duration,
    ) -> PadState {
        self.combos.update(profile, is_held, now);
        let switch_is_on = self.combos.is_on(profile, Control::StickSwitch);
        if switch_is_on && !self.switch_was_on {
            self.stick_is_dpad = !self.stick_is_dpad;
        }
        self.switch_was_on = switch_is_on;
        self.stick_is_dpad &= profile.tuning.stick_switch;

        let on = |control| self.combos.is_on(profile, control);
        evaluate(profile, on, self.stick_is_dpad, mouse)
    }

    /// Whether the keys of the left stick press the D-pad now.
    pub fn stick_is_dpad(&self) -> bool {
        self.stick_is_dpad
    }

    /// Whether `update` can give something else later, without another press or release.
    pub fn is_busy(&self) -> bool {
        self.combos.is_busy()
    }
}

fn evaluate(
    profile: &Profile,
    on: impl Fn(Control) -> bool,
    stick_is_dpad: bool,
    mouse: MouseSpeed,
) -> PadState {
    let tuning = &profile.tuning;

    let stick_presses = |button| {
        let (towards, away) = match button {
            Control::DpadUp => (Control::LeftStickUp, Control::LeftStickDown),
            Control::DpadDown => (Control::LeftStickDown, Control::LeftStickUp),
            Control::DpadLeft => (Control::LeftStickLeft, Control::LeftStickRight),
            Control::DpadRight => (Control::LeftStickRight, Control::LeftStickLeft),
            _ => return false,
        };
        stick_is_dpad && on(towards) && !on(away)
    };

    let buttons = BUTTONS
        .iter()
        .filter(|(control, _)| on(*control) || stick_presses(*control))
        .fold(0, |buttons, (_, bit)| buttons | bit);
    let trigger = |control| {
        if on(control) {
            scale_trigger(tuning.trigger_range)
        } else {
            0
        }
    };

    let limit = if on(Control::Limiter) {
        percent(tuning.limiter_range)
    } else {
        1.0
    };
    let stick = |directions: [Control; 4], uses_keys: bool, range: u8, uses_mouse: bool| {
        // Opposite directions cancel each other out.
        let axis = |plus, minus| f32::from(i8::from(on(plus)) - i8::from(on(minus)));
        let [up, down, left, right] = directions;
        let keys = if uses_keys {
            (axis(right, left), axis(up, down))
        } else {
            (0.0, 0.0)
        };
        // Only the keys obey the limiter and the range. The mouse has its own sensitivity.
        let keys = to_circle(keys.0, keys.1, percent(range) * limit);
        let mouse = if uses_mouse {
            mouse.push(profile)
        } else {
            (0.0, 0.0)
        };
        let (x, y) = to_circle_at_most(keys.0 + mouse.0, keys.1 + mouse.1);
        (axis_value(x), axis_value(y))
    };
    let (left_x, left_y) = stick(
        LEFT_STICK,
        !stick_is_dpad,
        tuning.left_stick_range,
        tuning.mouse_stick == MouseStick::Left,
    );
    let (right_x, right_y) = stick(
        RIGHT_STICK,
        true,
        tuning.right_stick_range,
        tuning.mouse_stick == MouseStick::Right,
    );

    PadState {
        buttons,
        left_trigger: trigger(Control::LeftTrigger),
        right_trigger: trigger(Control::RightTrigger),
        left_x,
        left_y,
        right_x,
        right_y,
    }
}

fn percent(value: u8) -> f32 {
    f32::from(value.min(100)) / 100.0
}

fn scale_trigger(range: u8) -> u8 {
    (percent(range) * 255.0).round() as u8
}

/// Gives a direction the length `radius`, so that diagonals are not faster.
fn to_circle(x: f32, y: f32, radius: f32) -> (f32, f32) {
    let length = x.hypot(y);
    if length == 0.0 {
        (0.0, 0.0)
    } else {
        (x / length * radius, y / length * radius)
    }
}

fn to_circle_at_most(x: f32, y: f32) -> (f32, f32) {
    if x.hypot(y) > 1.0 {
        to_circle(x, y, 1.0)
    } else {
        (x, y)
    }
}

fn axis_value(value: f32) -> i16 {
    (value.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::combo::Combo;
    use crate::profile::{Bindings, Preset};

    const TICK: Duration = Duration::from_millis(4);
    const FULL: i16 = i16::MAX;

    fn key(profile: &Profile, control: Control) -> Input {
        profile.bindings[&control][0].inputs()[0]
    }

    fn hold(profile: &Profile, is_held: impl Fn(Input) -> bool, mouse: MouseSpeed) -> PadState {
        Mapper::default().update(profile, is_held, mouse, Duration::ZERO)
    }

    fn press(profile: &Profile, controls: &[Control]) -> PadState {
        let held: HashSet<Input> = controls.iter().map(|c| key(profile, *c)).collect();
        hold(
            profile,
            |input| held.contains(&input),
            MouseSpeed::default(),
        )
    }

    fn wasd() -> Profile {
        let mut profile = Profile::new("Test", Preset::Wasd.bindings());
        profile
            .bindings
            .insert(Control::Limiter, vec![Input::Key(0x3A).into()]);
        profile
    }

    #[test]
    fn nothing_held_is_a_controller_at_rest() {
        assert_eq!(press(&wasd(), &[]), PadState::default());
    }

    #[test]
    fn every_button_sets_only_its_own_bit() {
        let mut profile = Profile::new("Test", Bindings::new());
        for (code, (control, _)) in (1..).zip(BUTTONS) {
            profile
                .bindings
                .insert(control, vec![Input::Key(code).into()]);
        }
        for (control, bit) in BUTTONS {
            assert_eq!(
                press(&profile, &[control]),
                PadState {
                    buttons: bit,
                    ..Default::default()
                }
            );
        }
    }

    #[test]
    fn any_of_several_keys_works() {
        let mut profile = wasd();
        let extra: Input = "mouse:left".parse().unwrap();
        let a = profile.bindings.get_mut(&Control::A).unwrap();
        a.push(extra.into());
        let state = hold(&profile, |input| input == extra, MouseSpeed::default());
        assert_eq!(state.buttons, 0x1000);
    }

    #[test]
    fn up_and_right_are_positive() {
        let state = press(&wasd(), &[Control::LeftStickUp]);
        assert_eq!((state.left_x, state.left_y), (0, FULL));
        let state = press(&wasd(), &[Control::RightStickRight]);
        assert_eq!((state.right_x, state.right_y), (FULL, 0));
        let state = press(&wasd(), &[Control::LeftStickDown]);
        assert_eq!((state.left_x, state.left_y), (0, -FULL));
    }

    #[test]
    fn opposite_directions_cancel() {
        let state = press(
            &wasd(),
            &[
                Control::LeftStickLeft,
                Control::LeftStickRight,
                Control::LeftStickUp,
            ],
        );
        assert_eq!((state.left_x, state.left_y), (0, FULL));
    }

    #[test]
    fn diagonals_stay_on_the_circle() {
        let state = press(&wasd(), &[Control::LeftStickUp, Control::LeftStickRight]);
        assert_eq!(state.left_x, state.left_y);
        let length = f32::from(state.left_x).hypot(f32::from(state.left_y));
        assert!((length - f32::from(FULL)).abs() < 2.0, "{length}");
    }

    #[test]
    fn range_and_limiter_shorten_the_push() {
        let mut profile = wasd();
        profile.tuning.left_stick_range = 80;
        profile.tuning.limiter_range = 50;
        profile.tuning.trigger_range = 50;
        let near = |value: i16, part: f32| (f32::from(value) - f32::from(FULL) * part).abs() < 2.0;
        assert!(near(press(&profile, &[Control::LeftStickUp]).left_y, 0.8));
        assert!(near(
            press(&profile, &[Control::LeftStickUp, Control::Limiter]).left_y,
            0.4
        ));
        assert_eq!(press(&profile, &[Control::LeftTrigger]).left_trigger, 128);
    }

    #[test]
    fn two_players_can_share_a_key() {
        let (one, two) = (wasd(), Profile::new("Other", Preset::Wasd.bindings()));
        let shared = key(&one, Control::A);
        for profile in [&one, &two] {
            let state = hold(profile, |input| input == shared, MouseSpeed::default());
            assert_eq!(state.buttons, 0x1000);
        }
    }

    /// Plays with a profile where Back and Y together switch the stick to the D-pad.
    struct Player {
        profile: Profile,
        mapper: Mapper,
        mouse: MouseSpeed,
        now: Duration,
    }

    impl Player {
        fn new() -> Self {
            let mut profile = wasd();
            profile.tuning.stick_switch = true;
            let switch = [Control::Back, Control::Y].map(|control| key(&profile, control));
            let switch = Combo::new(switch.to_vec()).unwrap();
            profile.bindings.insert(Control::StickSwitch, vec![switch]);
            Self {
                profile,
                mapper: Mapper::default(),
                mouse: MouseSpeed::default(),
                now: Duration::ZERO,
            }
        }

        /// Holds only these for a while, and gives the state at the end.
        fn hold(&mut self, controls: &[Control]) -> PadState {
            let held: HashSet<Input> = controls.iter().map(|c| key(&self.profile, *c)).collect();
            let mut state = PadState::default();
            for _ in 0..50 {
                self.now += TICK;
                let is_held = |input| held.contains(&input);
                state = self
                    .mapper
                    .update(&self.profile, is_held, self.mouse, self.now);
            }
            state
        }

        fn switch(&mut self) {
            assert_eq!(self.hold(&[Control::Back, Control::Y]), PadState::default());
            assert_eq!(self.hold(&[]), PadState::default());
        }
    }

    fn only_buttons(buttons: u16) -> PadState {
        PadState {
            buttons,
            ..PadState::default()
        }
    }

    #[test]
    fn the_stick_becomes_a_dpad_and_back() {
        use Control::*;

        let mut player = Player::new();
        assert_eq!(player.hold(&[LeftStickUp]).left_y, FULL);
        assert!(!player.mapper.stick_is_dpad());
        player.switch();
        assert!(player.mapper.stick_is_dpad());
        for (held, buttons) in [
            (vec![LeftStickUp], 0x0001),
            (vec![LeftStickDown], 0x0002),
            (vec![LeftStickLeft], 0x0004),
            (vec![LeftStickRight], 0x0008),
            (vec![LeftStickUp, LeftStickRight], 0x0009),
            (vec![LeftStickLeft, LeftStickRight, LeftStickUp], 0x0001),
            (vec![LeftStickUp, A], 0x1001),
            (vec![DpadDown], 0x0002),
        ] {
            assert_eq!(player.hold(&held), only_buttons(buttons), "{held:?}");
        }
        assert_eq!(player.hold(&[RightStickUp]).right_y, FULL);

        player.switch();
        assert!(!player.mapper.stick_is_dpad());
        let state = player.hold(&[LeftStickUp]);
        assert_eq!((state.buttons, state.left_y), (0, FULL));
    }

    #[test]
    fn holding_the_switch_counts_once() {
        let mut player = Player::new();
        for _ in 0..5 {
            let held = [Control::Back, Control::Y, Control::LeftStickUp];
            assert_eq!(player.hold(&held), only_buttons(0x0001));
        }
        // Its buttons still work on their own.
        player.hold(&[]);
        assert_eq!(player.hold(&[Control::Y]), only_buttons(0x8000));
        let state = player.hold(&[Control::LeftStickUp]);
        assert_eq!(state, only_buttons(0x0001));
    }

    #[test]
    fn without_the_setting_the_switch_does_nothing() {
        let mut player = Player::new();
        player.switch();
        player.profile.tuning.stick_switch = false;
        assert_eq!(player.hold(&[Control::LeftStickUp]).left_y, FULL);
        let held = [Control::Back, Control::Y];
        assert_eq!(player.hold(&held), only_buttons(0x8020));
        assert_eq!(player.hold(&[Control::LeftStickUp]).left_y, FULL);
        // Nothing to wait for, so its buttons act at once.
        assert_eq!(press(&player.profile, &held), only_buttons(0x8020));

        // Allowed again, it starts as the stick.
        player.profile.tuning.stick_switch = true;
        player.hold(&[]);
        assert_eq!(player.hold(&[Control::LeftStickUp]).left_y, FULL);
    }

    #[test]
    fn the_mouse_still_moves_a_switched_stick() {
        let mut player = Player::new();
        player.profile.tuning.mouse_stick = MouseStick::Left;
        for _ in 0..50 {
            player.mouse.advance(4, 0, TICK);
        }
        player.hold(&[Control::Back, Control::Y]);
        let state = player.hold(&[Control::LeftStickUp]);
        assert_eq!((state.buttons, state.left_y), (0x0001, 0));
        assert!(state.left_x > 0, "{state:?}");
    }

    fn with_mouse(stick: MouseStick, speed: MouseSpeed) -> PadState {
        let mut profile = wasd();
        profile.tuning.mouse_stick = stick;
        hold(&profile, |_| false, speed)
    }

    #[test]
    fn the_mouse_moves_only_the_chosen_stick() {
        let mut speed = MouseSpeed::default();
        for _ in 0..50 {
            speed.advance(4, -4, TICK);
        }
        assert_eq!(with_mouse(MouseStick::None, speed), PadState::default());
        let state = with_mouse(MouseStick::Right, speed);
        assert!(state.right_x > 0 && state.right_y > 0, "{state:?}");
        assert_eq!((state.left_x, state.left_y), (0, 0));
        let state = with_mouse(MouseStick::Left, speed);
        assert!(state.left_x > 0 && state.left_y > 0, "{state:?}");
    }

    #[test]
    fn the_stick_returns_soon_after_the_mouse_stops() {
        let mut speed = MouseSpeed::default();
        for _ in 0..50 {
            speed.advance(100, 0, TICK);
        }
        assert_eq!(with_mouse(MouseStick::Right, speed).right_x, FULL);
        // Far above full speed, so it takes a little longer than a normal movement.
        let mut waited = Duration::ZERO;
        while with_mouse(MouseStick::Right, speed) != PadState::default() {
            speed.advance(0, 0, TICK);
            waited += TICK;
        }
        assert!(waited < Duration::from_millis(150), "{waited:?}");
    }

    #[test]
    fn slow_movement_gets_past_the_deadzone() {
        let mut speed = MouseSpeed::default();
        for _ in 0..100 {
            speed.advance(1, 0, TICK * 5);
        }
        let push = f32::from(with_mouse(MouseStick::Right, speed).right_x) / f32::from(FULL);
        assert!((0.2..0.3).contains(&push), "{push}");
    }

    #[test]
    fn the_speed_does_not_depend_on_how_often_it_is_read() {
        let (mut often, mut rarely) = (MouseSpeed::default(), MouseSpeed::default());
        for _ in 0..100 {
            often.advance(4, 0, TICK);
        }
        for _ in 0..25 {
            rarely.advance(16, 0, TICK * 4);
        }
        assert!((often.x - rarely.x).abs() < 1.0, "{} {}", often.x, rarely.x);
    }
}
