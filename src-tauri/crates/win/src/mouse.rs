//! Mouse movement through Raw Input, which still reports it when a game holds the pointer in place.

use std::mem::size_of;
use std::sync::atomic::{AtomicI32, Ordering};

use windows::Win32::Devices::HumanInterfaceDevice::{
    HID_USAGE_GENERIC_MOUSE, HID_USAGE_PAGE_GENERIC,
};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Input::{
    GetRawInputData, HRAWINPUT, MOUSE_MOVE_ABSOLUTE, RAWINPUT, RAWINPUTDEVICE,
    RAWINPUTDEVICE_FLAGS, RAWINPUTHEADER, RID_INPUT, RIDEV_INPUTSINK, RIDEV_REMOVE, RIM_TYPEMOUSE,
    RegisterRawInputDevices,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, HWND_MESSAGE, WINDOW_EX_STYLE, WINDOW_STYLE,
};
use windows::core::{Result, w};

static MOVED_X: AtomicI32 = AtomicI32::new(0);
static MOVED_Y: AtomicI32 = AtomicI32::new(0);

/// The movement since the last call.
pub fn take_movement() -> (i32, i32) {
    (
        MOVED_X.swap(0, Ordering::Relaxed),
        MOVED_Y.swap(0, Ordering::Relaxed),
    )
}

/// Receives movement while it exists. The thread that makes it must run a message loop.
///
/// Windows sends raw mouse input to one window per process. Tauri asks for it once, when it
/// starts, so this must be made after that.
pub struct MovementWindow(HWND);

impl MovementWindow {
    pub fn new() -> Result<Self> {
        let window = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                None,
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )?
        };
        let window = Self(window);
        // Also while another program has the focus.
        register(RIDEV_INPUTSINK, window.0)?;
        Ok(window)
    }
}

impl Drop for MovementWindow {
    fn drop(&mut self) {
        let _ = register(RIDEV_REMOVE, HWND::default());
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

fn register(flags: RAWINPUTDEVICE_FLAGS, window: HWND) -> Result<()> {
    let device = RAWINPUTDEVICE {
        usUsagePage: HID_USAGE_PAGE_GENERIC,
        usUsage: HID_USAGE_GENERIC_MOUSE,
        dwFlags: flags,
        hwndTarget: window,
    };
    unsafe { RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32) }
}

/// Handles a `WM_INPUT` message.
pub fn on_raw_input(message: LPARAM) {
    let mut input = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    let read = unsafe {
        GetRawInputData(
            HRAWINPUT(message.0 as _),
            RID_INPUT,
            Some((&raw mut input).cast()),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if read == u32::MAX || read == 0 || input.header.dwType != RIM_TYPEMOUSE.0 {
        return;
    }
    let mouse = unsafe { input.data.mouse };
    // Pens and remote desktops report places instead of movement, which says nothing about speed.
    if mouse.usFlags.0 & MOUSE_MOVE_ABSOLUTE.0 != 0 {
        return;
    }
    MOVED_X.fetch_add(mouse.lLastX, Ordering::Relaxed);
    MOVED_Y.fetch_add(mouse.lLastY, Ordering::Relaxed);
}
