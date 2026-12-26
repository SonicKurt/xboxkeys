//! The platforms that can turn the controllers on by themselves: Steam, and programs such as
//! emulators.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Written as `steam`, or as the id of a program platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub enum Platform {
    Steam,
    Program(Uuid),
}

const STEAM: &str = "steam";

impl fmt::Display for Platform {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Steam => formatter.write_str(STEAM),
            Self::Program(id) => id.fmt(formatter),
        }
    }
}

impl From<Platform> for String {
    fn from(platform: Platform) -> Self {
        platform.to_string()
    }
}

impl FromStr for Platform {
    type Err = uuid::Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text == STEAM {
            Ok(Self::Steam)
        } else {
            text.parse().map(Self::Program)
        }
    }
}

impl TryFrom<String> for Platform {
    type Error = uuid::Error;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

/// The number that Steam gives a game.
pub type SteamId = u32;

/// What runs now, on the platforms that are turned on.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Running {
    pub steam: Option<SteamId>,
    pub programs: Vec<Uuid>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Game {
    Steam(SteamId),
    Program(Uuid),
}

impl Game {
    pub fn platform(self) -> Platform {
        match self {
            Self::Steam(_) => Platform::Steam,
            Self::Program(id) => Platform::Program(id),
        }
    }
}

impl Running {
    /// Programs come first, because Steam may be what opened them.
    pub fn games(&self) -> impl Iterator<Item = Game> {
        let programs = self.programs.iter().copied().map(Game::Program);
        programs.chain(self.steam.map(Game::Steam))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_form_round_trips() {
        for platform in [Platform::Steam, Platform::Program(Uuid::new_v4())] {
            let json = serde_json::to_string(&platform).unwrap();
            assert_eq!(serde_json::from_str::<Platform>(&json).unwrap(), platform);
        }
        assert_eq!(
            serde_json::to_string(&Platform::Steam).unwrap(),
            "\"steam\""
        );
        assert!(serde_json::from_str::<Platform>("\"xemu\"").is_err());
    }
}
