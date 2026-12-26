//! The platforms that can turn the controllers on by themselves: Steam, and programs such as
//! emulators.

use std::collections::HashMap;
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

/// A process, by the numbers that Windows gives it and the process that opened it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Process {
    pub id: u32,
    pub parent: u32,
}

/// All processes by the file name of their program, in lowercase.
pub type Processes = HashMap<String, Vec<Process>>;

/// A program platform that is open. The window gets only its id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct RunningProgram {
    pub id: Uuid,
    #[serde(skip)]
    pub processes: Vec<Process>,
}

/// What runs now, on the platforms that are turned on.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Running {
    pub steam: Option<SteamId>,
    pub programs: Vec<RunningProgram>,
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
        let programs = self.programs.iter().map(|it| Game::Program(it.id));
        programs.chain(self.steam.map(Game::Steam))
    }

    /// The processes of a program platform. Nothing for Steam games, and for what is closed.
    pub fn processes(&self, game: Game) -> &[Process] {
        let mut programs = self.programs.iter();
        let program = programs.find(|it| Game::Program(it.id) == game);
        program.map_or(&[], |it| &it.processes)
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

    #[test]
    fn the_window_gets_only_the_ids_of_programs() {
        let id = Uuid::new_v4();
        let running = Running {
            steam: None,
            programs: vec![RunningProgram {
                id,
                processes: vec![Process { id: 1, parent: 2 }],
            }],
        };
        let json = serde_json::to_value(&running).unwrap();
        assert_eq!(json, serde_json::json!({ "steam": null, "programs": [id] }));
    }
}
