//! Puts the app together, and decides when there is a window.

use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use tauri::{
    AppHandle, DeviceEventFilter, Emitter, Manager, RunEvent, WebviewWindowBuilder, WindowEvent,
};
use xboxkeys_core::announce::{Announcer, Message};
use xboxkeys_core::auto::Controllers;
use xboxkeys_core::launch::Launch;
use xboxkeys_core::platform::{Platform, Running};
use xboxkeys_core::store::Store;
use xboxkeys_win::{Config, Emulator, Notice, Overlay, Status};

use crate::{commands, tray, watch};

const WINDOW: &str = "main";

pub struct App {
    store: Mutex<Store>,
    pub emulator: Emulator,
    /// Whose players take part since the last start. Nothing means those of the players page.
    platform: Mutex<Option<Platform>>,
    /// What the last look found.
    running: Mutex<Running>,
}

/// The status of the emulation, and which platform started it.
#[derive(Clone, Serialize)]
pub struct FullStatus {
    #[serde(flatten)]
    pub status: Status,
    pub platform: Option<Platform>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl App {
    pub fn store(&self) -> MutexGuard<'_, Store> {
        lock(&self.store)
    }

    /// Turns the controllers on with the players of a platform, or else of the players page.
    /// Changes nothing if they are already on. Gives false if it failed.
    pub fn start(&self, platform: Option<Platform>) -> bool {
        self.emulator.start(|| {
            *lock(&self.platform) = platform;
            self.config()
        })
    }

    /// Applies changed settings to controllers that are on.
    pub fn update(&self) {
        self.emulator.update(|| self.config());
    }

    fn config(&self) -> Config {
        let platform = *lock(&self.platform);
        let store = self.store();
        Config {
            players: store.active_profiles(platform),
            block_keys: store.library().settings.options.block_keys,
        }
    }

    pub fn status(&self) -> FullStatus {
        self.with_platform(self.emulator.status())
    }

    fn with_platform(&self, status: Status) -> FullStatus {
        let platform = lock(&self.platform).filter(|_| status.running);
        FullStatus { status, platform }
    }

    pub fn controllers(&self) -> Controllers {
        let FullStatus { status, platform } = self.status();
        match platform {
            Some(platform) => Controllers::For(platform),
            None if status.running => Controllers::ByHand,
            None => Controllers::Off,
        }
    }

    pub fn running(&self) -> Running {
        lock(&self.running).clone()
    }

    /// Gives true if that is something new.
    pub fn set_running(&self, running: &Running) -> bool {
        let mut last = lock(&self.running);
        let is_new = *last != *running;
        if is_new {
            last.clone_from(running);
        }
        is_new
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
            commands::set_platform,
            commands::add_platform,
            commands::edit_platform,
            commands::remove_platform,
            commands::set_steam_exception,
            commands::steam_games,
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
    let announcer = Mutex::new(Announcer::default());
    let overlay = Overlay::new();
    let announce = move |app: &App, message: Message| {
        if app.store().library().settings.options.notifications {
            overlay.show(message);
        }
    };
    // This runs on the thread of the engine, so nothing in it may wait for the main thread.
    let emulator = Emulator::new(move |notice| match notice {
        Notice::Status(status) => {
            let app = handle.state::<App>();
            let status = app.with_platform(status);
            tray::show_status(&handle, &status, &app.store().library().settings.platforms);
            // Also while notifications are off, or it would not know what is new later.
            let message = lock(&announcer).status(
                status.status.running,
                &status.status.slots,
                status.status.error.as_deref(),
                status.platform.is_some(),
            );
            if let Some(message) = message {
                announce(&app, message);
            }
            let _ = handle.emit("status", status);
        }
        Notice::Preview(preview) => _ = handle.emit("preview", preview),
        Notice::Switched { player, is_dpad } => {
            announce(
                &handle.state::<App>(),
                Message::Switched { player, is_dpad },
            );
        }
    });
    app.manage(App {
        store: Mutex::new(store),
        emulator,
        platform: Mutex::default(),
        running: Mutex::default(),
    });
    tray::create(app)?;
    watch::start(app.clone());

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
    if !app.state::<App>().start(None) {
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
