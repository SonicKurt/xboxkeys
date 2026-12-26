//! What the keys are called on the keyboard layout in use.

use std::collections::HashMap;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    MAPVK_VK_TO_CHAR, MAPVK_VSC_TO_VK_EX, MapVirtualKeyW,
};
use xboxkeys_core::input::{Input, MouseButton, WheelDirection, is_printable, known_keys};

/// The name of every input, by its text form.
pub fn input_names() -> HashMap<String, String> {
    let mouse = MouseButton::ALL.into_iter().map(Input::Mouse);
    let wheel = WheelDirection::ALL.into_iter().map(Input::Wheel);
    known_keys()
        .map(Input::Key)
        .chain(mouse)
        .chain(wheel)
        .map(|input| {
            (
                input.to_string(),
                typed_character(input).unwrap_or_else(|| input.name()),
            )
        })
        .collect()
}

fn typed_character(input: Input) -> Option<String> {
    let Input::Key(code) = input else { return None };
    if !is_printable(code) {
        return None;
    }
    // The highest bit marks a dead key, such as an accent. The rest is the character.
    let character = unsafe {
        let key = MapVirtualKeyW(u32::from(code), MAPVK_VSC_TO_VK_EX);
        MapVirtualKeyW(key, MAPVK_VK_TO_CHAR) & 0x7FFF_FFFF
    };
    char::from_u32(character)
        .filter(|character| !character.is_control() && !character.is_whitespace())
        .map(|character| character.to_uppercase().collect())
}
