//! Finds out which games run. This only reads what Steam and Windows list, and never opens a game.

use std::mem::size_of;
use std::path::Path;
use std::time::{Duration, Instant};

use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::core::Owned;
use windows_registry::CURRENT_USER;
use xboxkeys_core::platform::{Process, Processes, SteamId};
use xboxkeys_core::steam::{self, SteamGame};

const STEAM: &str = r"Software\Valve\Steam";
/// Listing the processes takes longer than asking Steam, so it happens less often.
const LIST_EVERY: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Detector {
    processes: Processes,
    listed_at: Option<Instant>,
}

impl Detector {
    /// Gives the running Steam game and all processes, but only what is asked for.
    pub fn look(&mut self, steam: bool, programs: bool) -> (Option<SteamId>, &Processes) {
        if !steam && !programs {
            self.processes.clear();
            self.listed_at = None;
        } else if self.listed_at.is_none_or(|at| at.elapsed() >= LIST_EVERY) {
            // Without a new list, the last one is the best guess.
            if let Ok(processes) = list_processes() {
                self.processes = processes;
            }
            self.listed_at = Some(Instant::now());
        }
        // After a crash of Steam, the number of the last game may stay in the registry.
        let game = (steam && self.processes.contains_key("steam.exe"))
            .then(running_steam_game)
            .flatten();
        (game, &self.processes)
    }
}

fn running_steam_game() -> Option<SteamId> {
    let id = CURRENT_USER
        .open(STEAM)
        .ok()?
        .get_u32("RunningAppID")
        .ok()?;
    (id != 0).then_some(id)
}

fn list_processes() -> windows::core::Result<Processes> {
    let snapshot = unsafe { Owned::new(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?) };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut processes = Processes::new();
    unsafe { Process32FirstW(*snapshot, &mut entry)? };
    loop {
        let name = &entry.szExeFile;
        let end = name.iter().position(|unit| *unit == 0);
        let name = String::from_utf16_lossy(&name[..end.unwrap_or(name.len())]);
        let same_name = processes.entry(name.to_lowercase()).or_default();
        same_name.push(Process {
            id: entry.th32ProcessID,
            parent: entry.th32ParentProcessID,
        });
        // The end of the list is reported as an error.
        if unsafe { Process32NextW(*snapshot, &mut entry) }.is_err() {
            return Ok(processes);
        }
    }
}

/// The installed games by name, or nothing without Steam.
pub fn steam_games() -> Vec<SteamGame> {
    let folder = CURRENT_USER
        .open(STEAM)
        .and_then(|key| key.get_string("SteamPath"));
    folder.map_or_else(|_| Vec::new(), |it| steam::installed_games(Path::new(&it)))
}
