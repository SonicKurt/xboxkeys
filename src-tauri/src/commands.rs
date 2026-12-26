//! What the window can ask for. The TypeScript side is in `src/lib/ipc.ts`.

use std::collections::HashMap;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use xboxkeys_core::input::Input;
use xboxkeys_core::profile::{Bindings, Preset, Profile};
use xboxkeys_core::store::{Library, Options, Player, Store, StoreError};
use xboxkeys_win::driver::{self, DriverStatus, Outcome, Step};
use xboxkeys_win::{Status, startup};

use crate::app::App;

type Result<T> = std::result::Result<T, String>;

/// Long enough to find the key, and the same as the countdown in the window.
const RECORDING: Duration = Duration::from_secs(5);

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Runs something slow without holding up the other commands.
async fn in_background<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&AppHandle, &App) -> T + Send + 'static,
) -> Result<T> {
    tauri::async_runtime::spawn_blocking(move || work(&app, &app.state::<App>()))
        .await
        .map_err(text)
}

/// Changes the store, and applies the change to controllers that are on.
fn change<T>(
    app: &App,
    edit: impl FnOnce(&mut Store) -> std::result::Result<T, StoreError>,
) -> Result<(T, Library)> {
    let (value, library) = {
        let mut store = app.store();
        let value = edit(&mut store).map_err(text)?;
        (value, store.library().clone())
    };
    app.emulator.update(app.config());
    Ok((value, library))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Loaded {
    library: Library,
    status: Status,
    input_names: HashMap<String, String>,
    start_with_windows: bool,
    /// The full path of the app, for scripts.
    program: String,
}

#[tauri::command(async)]
pub fn load(app: State<App>) -> Result<Loaded> {
    Ok(Loaded {
        library: app.store().library().clone(),
        status: app.emulator.status(),
        input_names: xboxkeys_win::input_names(),
        start_with_windows: startup::is_enabled(),
        program: std::env::current_exe().map_err(text)?.display().to_string(),
    })
}

#[derive(Serialize)]
pub struct Created {
    id: String,
    library: Library,
}

#[tauri::command(async)]
pub fn create_profile(app: State<App>, name: String, from: Option<String>) -> Result<Created> {
    let from = from.map(|id| parse_id(&id)).transpose()?;
    let (id, library) = change(&app, |store| store.create(&name, from))?;
    Ok(Created {
        id: id.to_string(),
        library,
    })
}

#[tauri::command(async)]
pub fn rename_profile(app: State<App>, id: String, name: String) -> Result<Library> {
    let id = parse_id(&id)?;
    Ok(change(&app, |store| store.rename(id, &name))?.1)
}

#[tauri::command(async)]
pub fn save_profile(app: State<App>, profile: Profile) -> Result<Library> {
    Ok(change(&app, |store| store.update(profile))?.1)
}

#[tauri::command(async)]
pub fn delete_profile(app: State<App>, id: String) -> Result<Library> {
    let id = parse_id(&id)?;
    Ok(change(&app, |store| store.delete(id))?.1)
}

#[tauri::command]
pub fn default_bindings(preset: Preset) -> Bindings {
    preset.bindings()
}

#[tauri::command(async)]
pub fn set_player(app: State<App>, index: usize, player: Player) -> Result<Library> {
    Ok(change(&app, |store| store.set_player(index, player))?.1)
}

#[tauri::command(async)]
pub fn set_options(app: State<App>, options: Options) -> Result<Library> {
    Ok(change(&app, |store| store.set_options(options))?.1)
}

/// Gives the new state, as Windows sees it.
#[tauri::command(async)]
pub fn set_start_with_windows(enabled: bool) -> Result<bool> {
    startup::set_enabled(enabled).map_err(text)?;
    Ok(startup::is_enabled())
}

/// The result arrives as a `status` event.
#[tauri::command]
pub async fn start(app: AppHandle) -> Result<()> {
    in_background(app, |_, app| _ = app.emulator.start(app.config())).await
}

#[tauri::command]
pub async fn stop(app: AppHandle) -> Result<()> {
    in_background(app, |_, app| app.emulator.stop()).await
}

#[tauri::command]
pub async fn record_input(app: AppHandle) -> Result<Option<Input>> {
    in_background(app, |_, app| app.emulator.record(RECORDING))
        .await?
        .map_err(text)
}

#[tauri::command(async)]
pub fn cancel_recording(app: State<App>) {
    app.emulator.cancel_recording();
}

#[tauri::command]
pub async fn driver_status(app: AppHandle) -> Result<DriverStatus> {
    in_background(app, |_, _| driver::status()).await
}

#[tauri::command]
pub async fn install_driver(app: AppHandle) -> Result<Outcome> {
    in_background(app, |handle, _| {
        driver::install(|step| report(handle, step))
    })
    .await?
    .map_err(text)
}

#[tauri::command]
pub async fn uninstall_driver(app: AppHandle) -> Result<Outcome> {
    in_background(app, |handle, app| {
        app.emulator.stop();
        driver::uninstall(|step| report(handle, step))
    })
    .await?
    .map_err(text)
}

fn report(app: &AppHandle, step: Step) {
    let _ = app.emit("driver-step", step);
}

fn parse_id<T: std::str::FromStr>(id: &str) -> Result<T> {
    id.parse().map_err(|_| text(StoreError::NoSuchProfile))
}
