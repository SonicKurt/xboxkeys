//! Keys, mouse buttons and wheel directions that can be mapped.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Marks the keys that share a scan code with another key, such as the arrows and the numpad.
pub const EXTENDED: u16 = 0xE000;

pub const ESCAPE: Input = Input::Key(0x01);
pub const F12: Input = Input::Key(0x58);
const CTRL: [Input; 2] = [Input::Key(0x1D), Input::Key(EXTENDED | 0x1D)];
const SHIFT: [Input; 2] = [Input::Key(0x2A), Input::Key(0x36)];

/// One thing a player can press. It is stored as text, such as `key:30` or `mouse:left`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Input {
    /// A scan code, which names a place on the keyboard and not a letter.
    Key(u16),
    Mouse(MouseButton),
    Wheel(WheelDirection),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WheelDirection {
    Up,
    Down,
    Left,
    Right,
}

impl MouseButton {
    pub const ALL: [Self; 5] = [
        Self::Left,
        Self::Right,
        Self::Middle,
        Self::Back,
        Self::Forward,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Middle => "middle",
            Self::Back => "back",
            Self::Forward => "forward",
        }
    }
}

impl WheelDirection {
    pub const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];

    fn id(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

impl Input {
    pub fn is_ctrl(self) -> bool {
        CTRL.contains(&self)
    }

    pub fn is_shift(self) -> bool {
        SHIFT.contains(&self)
    }

    /// The name of an input on a US keyboard.
    pub fn name(self) -> String {
        match self {
            Self::Key(code) => {
                key_name(code).map_or_else(|| format!("Key {code:#X}"), str::to_owned)
            }
            Self::Mouse(MouseButton::Left) => "Left click".into(),
            Self::Mouse(MouseButton::Right) => "Right click".into(),
            Self::Mouse(MouseButton::Middle) => "Middle click".into(),
            Self::Mouse(MouseButton::Back) => "Mouse back".into(),
            Self::Mouse(MouseButton::Forward) => "Mouse forward".into(),
            Self::Wheel(direction) => format!("Wheel {}", direction.id()),
        }
    }
}

impl fmt::Display for Input {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Key(code) => write!(f, "key:{code}"),
            Self::Mouse(button) => write!(f, "mouse:{}", button.id()),
            Self::Wheel(direction) => write!(f, "wheel:{}", direction.id()),
        }
    }
}

impl From<Input> for String {
    fn from(input: Input) -> Self {
        input.to_string()
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("\"{0}\" is not a known key or mouse input")]
pub struct UnknownInput(String);

impl FromStr for Input {
    type Err = UnknownInput;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let unknown = || UnknownInput(text.to_owned());
        let (kind, value) = text.split_once(':').ok_or_else(unknown)?;
        match kind {
            "key" => value.parse().ok().map(Self::Key),
            "mouse" => MouseButton::ALL
                .into_iter()
                .find(|b| b.id() == value)
                .map(Self::Mouse),
            "wheel" => WheelDirection::ALL
                .into_iter()
                .find(|d| d.id() == value)
                .map(Self::Wheel),
            _ => None,
        }
        .ok_or_else(unknown)
    }
}

impl TryFrom<String> for Input {
    type Error = UnknownInput;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

/// Whether the keyboard layout decides what this key types.
pub fn is_printable(code: u16) -> bool {
    matches!(code, 0x02..=0x0D | 0x10..=0x1B | 0x1E..=0x29 | 0x2B..=0x35 | 0x56)
}

/// Every scan code with a name.
pub fn known_keys() -> impl Iterator<Item = u16> {
    (0..=0xFF)
        .flat_map(|code| [code, EXTENDED | code])
        .filter(|code| key_name(*code).is_some())
}

pub fn key_name(code: u16) -> Option<&'static str> {
    const DIGITS: [&str; 12] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="];
    const TOP: [&str; 12] = ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]"];
    const HOME: [&str; 12] = ["A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'", "`"];
    const BOTTOM: [&str; 11] = ["\\", "Z", "X", "C", "V", "B", "N", "M", ",", ".", "/"];
    const FUNCTION: [&str; 10] = ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10"];
    const NUMPAD: [&str; 13] = [
        "Num 7", "Num 8", "Num 9", "Num -", "Num 4", "Num 5", "Num 6", "Num +", "Num 1", "Num 2",
        "Num 3", "Num 0", "Num .",
    ];
    const HIGH: [&str; 11] = [
        "F13", "F14", "F15", "F16", "F17", "F18", "F19", "F20", "F21", "F22", "F23",
    ];

    let at = |names: &[&'static str], first: u16| names.get(usize::from(code - first)).copied();
    match code {
        0x01 => Some("Esc"),
        0x02..=0x0D => at(&DIGITS, 0x02),
        0x0E => Some("Backspace"),
        0x0F => Some("Tab"),
        0x10..=0x1B => at(&TOP, 0x10),
        0x1C => Some("Enter"),
        0x1D => Some("Left Ctrl"),
        0x1E..=0x29 => at(&HOME, 0x1E),
        0x2A => Some("Left Shift"),
        0x2B..=0x35 => at(&BOTTOM, 0x2B),
        0x36 => Some("Right Shift"),
        0x37 => Some("Num *"),
        0x38 => Some("Left Alt"),
        0x39 => Some("Space"),
        0x3A => Some("Caps Lock"),
        0x3B..=0x44 => at(&FUNCTION, 0x3B),
        0x45 => Some("Pause"),
        0x46 => Some("Scroll Lock"),
        0x47..=0x53 => at(&NUMPAD, 0x47),
        0x56 => Some("<"),
        0x57 => Some("F11"),
        0x58 => Some("F12"),
        0x64..=0x6E => at(&HIGH, 0x64),
        0x76 => Some("F24"),
        0xE010 => Some("Previous track"),
        0xE019 => Some("Next track"),
        0xE01C => Some("Num Enter"),
        0xE01D => Some("Right Ctrl"),
        0xE020 => Some("Mute"),
        0xE022 => Some("Play"),
        0xE024 => Some("Stop"),
        0xE02E => Some("Volume down"),
        0xE030 => Some("Volume up"),
        0xE035 => Some("Num /"),
        0xE037 => Some("Print Screen"),
        0xE038 => Some("Right Alt"),
        0xE045 => Some("Num Lock"),
        0xE046 => Some("Break"),
        0xE047 => Some("Home"),
        0xE048 => Some("Up arrow"),
        0xE049 => Some("Page Up"),
        0xE04B => Some("Left arrow"),
        0xE04D => Some("Right arrow"),
        0xE04F => Some("End"),
        0xE050 => Some("Down arrow"),
        0xE051 => Some("Page Down"),
        0xE052 => Some("Insert"),
        0xE053 => Some("Delete"),
        0xE05B => Some("Left Win"),
        0xE05C => Some("Right Win"),
        0xE05D => Some("Menu"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_form_round_trips() {
        let mouse = MouseButton::ALL.into_iter().map(Input::Mouse);
        let wheel = WheelDirection::ALL.into_iter().map(Input::Wheel);
        for input in known_keys().map(Input::Key).chain(mouse).chain(wheel) {
            assert_eq!(input.to_string().parse::<Input>().unwrap(), input);
        }
    }

    #[test]
    fn unknown_text_is_refused() {
        for text in [
            "",
            "key",
            "key:",
            "key:-1",
            "key:70000",
            "mouse:up",
            "wheel:back",
            "pad:1",
        ] {
            assert!(text.parse::<Input>().is_err(), "{text}");
        }
    }

    #[test]
    fn arrows_differ_from_the_numpad() {
        assert_eq!(key_name(0x48), Some("Num 8"));
        assert_eq!(key_name(EXTENDED | 0x48), Some("Up arrow"));
    }

    #[test]
    fn letters_have_the_right_place() {
        for (code, name) in [
            (0x11, "W"),
            (0x1E, "A"),
            (0x1F, "S"),
            (0x20, "D"),
            (0x2C, "Z"),
            (0x35, "/"),
        ] {
            assert_eq!(key_name(code), Some(name));
        }
    }
}
