//! Turns the controllers on and off when games of the chosen platforms open and close.

use std::thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager};
use xboxkeys_core::auto::{Action, Auto};
use xboxkeys_win::platforms::Detector;

use crate::app::App;

/// Short, because some games look for controllers only when they start.
const LOOK_EVERY: Duration = Duration::from_millis(250);

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let state = app.state::<App>();
        let mut detector = Detector::default();
        let mut auto = Auto::default();
        loop {
            thread::sleep(LOOK_EVERY);
            let platforms = state.store().library().settings.platforms.clone();
            let has_programs = platforms.programs.iter().any(|it| it.settings.enabled);
            let (steam, processes) = detector.look(platforms.steam.enabled, has_programs);
            let running = platforms.find_running(steam, processes);
            if state.set_running(&running) {
                let _ = app.emit("running", &running);
            }
            let running = platforms.without_exceptions(running);
            match auto.step(Instant::now(), &running, state.controllers()) {
                // If this fails, no window opens, because it would cover the game.
                Some(Action::Start(platform)) => _ = state.start(Some(platform)),
                Some(Action::Stop) => state.emulator.stop(),
                None => {}
            }
        }
    });
}
