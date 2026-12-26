//! Opens the app when the person signs in to Windows.

use std::io;

use windows_registry::{CURRENT_USER, Result};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where Task Manager keeps what the person switched off there.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
/// The uninstaller of Tauri removes the entry with the name of the product.
const NAME: &str = "xboxkeys";

pub fn is_enabled() -> bool {
    let listed = CURRENT_USER
        .open(RUN)
        .is_ok_and(|key| key.get_string(NAME).is_ok());
    let switched_off = CURRENT_USER
        .open(APPROVED)
        .and_then(|key| key.get_value(NAME))
        // An odd first byte means off.
        .is_ok_and(|value| value.first().is_some_and(|state| state % 2 == 1));
    listed && !switched_off
}

pub fn set_enabled(enabled: bool) -> io::Result<()> {
    let program = std::env::current_exe()?;
    write(enabled, &format!("\"{}\"", program.display())).map_err(io::Error::other)
}

fn write(enabled: bool, command: &str) -> Result<()> {
    let run = CURRENT_USER.create(RUN)?;
    if enabled {
        run.set_string(NAME, command)?;
    } else if run.get_string(NAME).is_ok() {
        run.remove_value(NAME)?;
    }
    if let Ok(approved) = CURRENT_USER.create(APPROVED)
        && approved.get_value(NAME).is_ok()
    {
        approved.remove_value(NAME)?;
    }
    Ok(())
}
