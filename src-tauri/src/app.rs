//! Puts the app together, and decides when there is a window.

use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::{
    AppHandle, DeviceEventFilter, Emitter, Manager, RunEvent, WebviewWindowBuilder, WindowEvent,
};
use xboxkeys_core::launch::Launch;
use xboxkeys_core::store::Store;
use xboxkeys_win::{Config, Emulator, Notice};

use crate::{commands, tray};

const WINDOW: &str = "main";

pub struct App {
    store: Mutex<Store>,
    pub emulator: Emulator,
}

impl App {
    pub fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn config(&self) -> Config {
        let store = self.store();
        Config {
            players: store.active_profiles(),
            block_keys: store.library().settings.options.block_keys,
        }
    }
}

pub fn run() {
    let app = tauri::Builder::default()
        // Must come first, so that a second copy ends before it does anything.
        .plugin(tauri_plugin_single_instance::init(|app, arguments, _| {
            on_second_launch(app, Launch::from_arguments(arguments));
        }))
        // Otherwise Tauri listens to the keyboard itself while its window has the focus, and
        // then the hooks get nothing.
        .device_event_filter(DeviceEventFilter::Always)
        .invoke_handler(tauri::generate_handler![
            commands::load,
            commands::create_profile,
            commands::rename_profile,
            commands::save_profile,
            commands::delete_profile,
            commands::default_bindings,
            commands::set_player,
            commands::set_options,
            commands::set_start_with_windows,
            commands::start,
            commands::stop,
            commands::record_input,
            commands::cancel_recording,
            commands::driver_status,
            commands::install_driver,
            commands::uninstall_driver,
        ])
        .setup(|app| set_up(app.handle()))
        .build(tauri::generate_context!());

    let app = match app {
        Ok(app) => app,
        Err(error) => {
            xboxkeys_win::show_error(&format!("xboxkeys could not start.\n\n{error}"));
            std::process::exit(1);
        }
    };
    app.run(|app, event| match event {
        // There is no exit code when the last window was closed, and one when the app must end.
        RunEvent::ExitRequested {
            api, code: None, ..
        } => {
            if app
                .state::<App>()
                .store()
                .library()
                .settings
                .options
                .close_to_tray
            {
                api.prevent_exit();
            }
        }
        // Nobody is left to see which key was recorded, and the next key must work normally.
        RunEvent::WindowEvent {
            event: WindowEvent::Destroyed,
            ..
        } => {
            app.state::<App>().emulator.cancel_recording();
        }
        RunEvent::Exit => app.state::<App>().emulator.stop(),
        _ => {}
    });
}

fn set_up(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let launch = Launch::from_arguments(std::env::args());
    if matches!(launch, Launch::Stop | Launch::Quit) {
        // Only for a copy that already runs, and there is none.
        std::process::exit(0);
    }

    let store = Store::open(app.path().app_config_dir()?)?;
    let start_hidden = store.library().settings.options.start_hidden;
    let handle = app.clone();
    // This runs on the thread of the engine, so nothing in it may wait for the main thread.
    let emulator = Emulator::new(move |notice| match notice {
        Notice::Status(status) => {
            tray::show_running(&handle, status.running);
            let _ = handle.emit("status", status);
        }
        Notice::Preview(preview) => _ = handle.emit("preview", preview),
    });
    app.manage(App {
        store: Mutex::new(store),
        emulator,
    });
    tray::create(app)?;

    match launch {
        Launch::Start => start_without_window(app),
        Launch::Window if !start_hidden => show_window(app),
        _ => {}
    }
    Ok(())
}

fn on_second_launch(app: &AppHandle, launch: Launch) {
    match launch {
        Launch::Window => show_window(app),
        Launch::Tray => {}
        Launch::Start => start_without_window(app),
        Launch::Stop => {
            let app = app.clone();
            std::thread::spawn(move || app.state::<App>().emulator.stop());
        }
        Launch::Quit => app.exit(0),
    }
}

fn start_without_window(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || start_or_explain(&app));
}

/// Starts the controllers, and opens the window only if that fails.
pub fn start_or_explain(app: &AppHandle) {
    let state = app.state::<App>();
    if !state.emulator.start(state.config()) {
        show_window(app);
    }
}

/// The window exists only while it is open. In the tray, the app uses little memory.
pub fn show_window(app: &AppHandle) {
    let app = app.clone();
    // On Windows, making a window from an event on the main thread never returns.
    std::thread::spawn(move || {
        if let Some(window) = app.get_webview_window(WINDOW) {
            let _ = window.unminimize();
            let _ = window.set_focus();
            return;
        }
        let config = app
            .config()
            .app
            .windows
            .iter()
            .find(|window| window.label == WINDOW);
        let Some(config) = config else { return };
        let window = WebviewWindowBuilder::from_config(&app, config).and_then(|it| it.build());
        match window {
            Ok(window) => _ = window.set_focus(),
            // Two clicks on the tray icon can both get here.
            Err(
                tauri::Error::WindowLabelAlreadyExists(_)
                | tauri::Error::WebviewLabelAlreadyExists(_),
            ) => {}
            Err(error) => {
                xboxkeys_win::show_error(&format!("The window could not open.\n\n{error}"));
            }
        }
    });
}
