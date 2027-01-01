//! The parts of xboxkeys that talk to Windows and to the ViGEmBus driver.
#![cfg(windows)]

pub mod driver;
mod emulator;
mod engine;
mod hooks;
mod mouse;
mod names;
mod overlay;
mod pads;
pub mod platforms;
pub mod startup;

pub use emulator::{Config, Emulator, Notice, Status};
pub use engine::Preview;
pub use names::input_names;
pub use overlay::Overlay;

/// Shows an error when there is no window that could.
pub fn show_error(text: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    use windows::core::{HSTRING, w};

    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(text),
            w!("xboxkeys"),
            MB_OK | MB_ICONERROR,
        )
    };
}
