//! What a player's keys do.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::combo::Combo;
use crate::input::{EXTENDED, Input};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Control {
    A,
    B,
    X,
    Y,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
    LeftBumper,
    RightBumper,
    LeftTrigger,
    RightTrigger,
    LeftThumb,
    RightThumb,
    Back,
    Start,
    Guide,
    LeftStickUp,
    LeftStickDown,
    LeftStickLeft,
    LeftStickRight,
    RightStickUp,
    RightStickDown,
    RightStickLeft,
    RightStickRight,
    /// While held, both sticks move only part of the way.
    Limiter,
    /// Lets the keys of the left stick press the D-pad, until it is pressed again. Always a
    /// combination, and it works only if the tuning allows it.
    StickSwitch,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MouseStick {
    #[default]
    None,
    Left,
    Right,
}

/// All values are percentages.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Tuning {
    pub left_stick_range: u8,
    pub right_stick_range: u8,
    pub trigger_range: u8,
    pub limiter_range: u8,
    pub mouse_stick: MouseStick,
    pub mouse_sensitivity: u8,
    /// The smallest push from the mouse, to get past the part of the stick that a game ignores.
    pub mouse_deadzone: u8,
    pub mouse_invert_y: bool,
    /// Allows `Control::StickSwitch`.
    pub stick_switch: bool,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            left_stick_range: 100,
            right_stick_range: 100,
            trigger_range: 100,
            limiter_range: 50,
            mouse_stick: MouseStick::None,
            mouse_sensitivity: 50,
            mouse_deadzone: 20,
            mouse_invert_y: false,
            stick_switch: false,
        }
    }
}

impl Tuning {
    fn clamp(&mut self) {
        for range in [
            &mut self.left_stick_range,
            &mut self.right_stick_range,
            &mut self.trigger_range,
            &mut self.limiter_range,
            &mut self.mouse_sensitivity,
        ] {
            *range = (*range).clamp(1, 100);
        }
        self.mouse_deadzone = self.mouse_deadzone.min(90);
    }
}

/// Any one of its combinations presses a control.
pub type Bindings = BTreeMap<Control, Vec<Combo>>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub bindings: Bindings,
    #[serde(default)]
    pub tuning: Tuning,
}

impl Profile {
    pub fn new(name: impl Into<String>, bindings: Bindings) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            bindings,
            tuning: Tuning::default(),
        }
    }

    fn uses(&self, control: Control) -> bool {
        control != Control::StickSwitch || self.tuning.stick_switch
    }

    /// Everything that can press a control now.
    pub fn combos(&self) -> impl Iterator<Item = &Combo> {
        let used = self.bindings.iter().filter(|it| self.uses(*it.0));
        used.flat_map(|(_, combos)| combos)
    }

    /// What can press this control now.
    pub fn combos_of(&self, control: Control) -> &[Combo] {
        let combos = self.bindings.get(&control);
        combos.map_or(&[], |it| if self.uses(control) { it } else { &[] })
    }

    pub fn inputs(&self) -> impl Iterator<Item = Input> {
        self.combos()
            .flat_map(|combo| combo.inputs().iter().copied())
    }

    /// Repairs values that the app itself would never write.
    pub fn normalize(&mut self) {
        self.tuning.clamp();
        if let Some(combos) = self.bindings.get_mut(&Control::StickSwitch) {
            combos.retain(|combo| combo.inputs().len() > 1);
        }
        for combos in self.bindings.values_mut() {
            let mut seen = Vec::with_capacity(combos.len());
            combos.retain(|combo| {
                let new = !seen.contains(combo);
                seen.push(combo.clone());
                new
            });
        }
        self.bindings.retain(|_, combos| !combos.is_empty());
    }
}

/// A ready-made set of keys. The two do not share any key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Preset {
    Wasd,
    Numpad,
}

impl Preset {
    pub fn bindings(self) -> Bindings {
        use Control::*;
        const EXT: u16 = EXTENDED;

        let keys: &[(Control, u16)] = match self {
            Self::Wasd => &[
                (LeftStickUp, 0x11),     // W
                (LeftStickLeft, 0x1E),   // A
                (LeftStickDown, 0x1F),   // S
                (LeftStickRight, 0x20),  // D
                (RightStickUp, 0x17),    // I
                (RightStickLeft, 0x24),  // J
                (RightStickDown, 0x25),  // K
                (RightStickRight, 0x26), // L
                (DpadUp, 0x14),          // T
                (DpadLeft, 0x21),        // F
                (DpadDown, 0x22),        // G
                (DpadRight, 0x23),       // H
                (A, 0x39),               // Space
                (B, 0x2E),               // C
                (X, 0x10),               // Q
                (Y, 0x12),               // E
                (LeftBumper, 0x02),      // 1
                (RightBumper, 0x03),     // 2
                (LeftTrigger, 0x2A),     // Left Shift
                (RightTrigger, 0x13),    // R
                (LeftThumb, 0x2C),       // Z
                (RightThumb, 0x2D),      // X
                (Back, 0x04),            // 3
                (Start, 0x05),           // 4
            ],
            Self::Numpad => &[
                (LeftStickUp, EXT | 0x48), // Arrows
                (LeftStickLeft, EXT | 0x4B),
                (LeftStickDown, EXT | 0x50),
                (LeftStickRight, EXT | 0x4D),
                (RightStickUp, 0x48),       // Num 8
                (RightStickLeft, 0x4B),     // Num 4
                (RightStickDown, 0x4C),     // Num 5
                (RightStickRight, 0x4D),    // Num 6
                (DpadUp, EXT | 0x47),       // Home
                (DpadLeft, EXT | 0x53),     // Delete
                (DpadDown, EXT | 0x4F),     // End
                (DpadRight, EXT | 0x51),    // Page Down
                (A, 0x52),                  // Num 0
                (B, 0x53),                  // Num .
                (X, 0x4F),                  // Num 1
                (Y, 0x50),                  // Num 2
                (LeftBumper, 0x47),         // Num 7
                (RightBumper, 0x49),        // Num 9
                (LeftTrigger, 0x51),        // Num 3
                (RightTrigger, EXT | 0x1C), // Num Enter
                (LeftThumb, EXT | 0x35),    // Num /
                (RightThumb, 0x37),         // Num *
                (Back, 0x4A),               // Num -
                (Start, 0x4E),              // Num +
            ],
        };
        keys.iter()
            .map(|&(control, code)| (control, vec![Input::Key(code).into()]))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::input::key_name;

    #[test]
    fn presets_never_share_a_key() {
        let mut seen = HashSet::new();
        for preset in [Preset::Wasd, Preset::Numpad] {
            for input in Profile::new("Test", preset.bindings()).inputs() {
                assert!(seen.insert(input), "{} is used twice", input.name());
                let Input::Key(code) = input else {
                    panic!("only keys expected")
                };
                assert!(key_name(code).is_some());
            }
        }
    }

    #[test]
    fn json_uses_readable_names() {
        let mut profile = Profile::new("Test", Bindings::new());
        profile
            .bindings
            .insert(Control::DpadUp, vec!["wheel:up".parse().unwrap()]);
        profile
            .bindings
            .insert(Control::A, vec!["key:3+key:2".parse().unwrap()]);
        let json = serde_json::to_value(&profile).unwrap();
        assert_eq!(json["bindings"]["dpadUp"][0], "wheel:up");
        assert_eq!(json["bindings"]["a"][0], "key:2+key:3");
        assert_eq!(json["tuning"]["mouseStick"], "none");
        assert_eq!(serde_json::from_value::<Profile>(json).unwrap(), profile);
    }

    #[test]
    fn a_profile_from_an_older_version_has_no_stick_switch() {
        let profile = Profile::new("Test", Preset::Wasd.bindings());
        let mut json = serde_json::to_value(&profile).unwrap();
        let tuning = json["tuning"].as_object_mut().unwrap();
        assert_eq!(tuning.remove("stickSwitch"), Some(false.into()));
        assert_eq!(serde_json::from_value::<Profile>(json).unwrap(), profile);
    }

    #[test]
    fn the_stick_switch_is_a_combination_and_counts_only_if_allowed() {
        let [one, two] = [1, 2].map(Input::Key);
        let both = Combo::new(vec![one, two]).unwrap();
        let mut profile = Profile::new("Test", Bindings::new());
        profile
            .bindings
            .insert(Control::StickSwitch, vec![one.into(), both.clone()]);
        profile.normalize();
        assert_eq!(
            profile.bindings[&Control::StickSwitch],
            std::slice::from_ref(&both)
        );

        assert_eq!(profile.inputs().count(), 0);
        assert!(profile.combos_of(Control::StickSwitch).is_empty());
        profile.tuning.stick_switch = true;
        assert_eq!(profile.inputs().collect::<Vec<_>>(), [one, two]);
        assert_eq!(profile.combos_of(Control::StickSwitch), [both]);

        let single = vec![one.into()];
        profile.bindings.insert(Control::StickSwitch, single);
        profile.normalize();
        assert!(profile.bindings.is_empty());
    }

    #[test]
    fn normalize_repairs_bad_values() {
        let mut profile = Profile::new("Test", Bindings::new());
        profile.tuning.left_stick_range = 0;
        profile.tuning.mouse_sensitivity = 255;
        profile.tuning.mouse_deadzone = 100;
        profile.bindings.insert(
            Control::A,
            [1, 2, 1].map(|code| Input::Key(code).into()).to_vec(),
        );
        profile.bindings.insert(Control::B, vec![]);
        profile.normalize();
        assert_eq!(profile.tuning.left_stick_range, 1);
        assert_eq!(profile.tuning.mouse_sensitivity, 100);
        assert_eq!(profile.tuning.mouse_deadzone, 90);
        assert_eq!(
            profile.bindings[&Control::A],
            [1, 2].map(|code| Input::Key(code).into())
        );
        assert!(!profile.bindings.contains_key(&Control::B));
    }
}
