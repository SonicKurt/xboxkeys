//! The icon next to the clock. It stays when the window is closed.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::app::{self, App};

const ID: &str = "main";

/// The menu item that starts or stops the controllers.
struct Toggle(MenuItem<Wry>);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open xboxkeys", true, None::<&str>)?;
    let toggle = MenuItem::with_id(app, "toggle", toggle_text(false), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let line = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&open, &toggle, &line, &quit])?;

    let mut tray = TrayIconBuilder::with_id(ID)
        .tooltip(tooltip(false))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => app::show_window(app),
            "toggle" => toggle_controllers(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                app::show_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    app.manage(Toggle(toggle));
    Ok(())
}

/// May be called from any thread, and does not wait.
pub fn show_running(app: &AppHandle, running: bool) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(toggle) = handle.try_state::<Toggle>() {
            let _ = toggle.0.set_text(toggle_text(running));
        }
        if let Some(tray) = handle.tray_by_id(ID) {
            let _ = tray.set_tooltip(Some(tooltip(running)));
        }
    });
}

fn toggle_controllers(app: &AppHandle) {
    let app = app.clone();
    // Plugging in takes a moment, and the menu must not freeze.
    std::thread::spawn(move || {
        let state = app.state::<App>();
        if state.emulator.status().running {
            state.emulator.stop();
        } else {
            app::start_or_explain(&app);
        }
    });
}

fn toggle_text(running: bool) -> &'static str {
    if running {
        "Stop controllers"
    } else {
        "Start controllers"
    }
}

fn tooltip(running: bool) -> &'static str {
    if running {
        "xboxkeys: controllers on"
    } else {
        "xboxkeys: controllers off"
    }
}
