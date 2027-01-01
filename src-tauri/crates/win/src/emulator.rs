//! Starts and stops the emulation, and records keys.

use std::collections::HashSet;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde::Serialize;
use xboxkeys_core::PLAYERS;
use xboxkeys_core::combo::Combo;
use xboxkeys_core::input::{ESCAPE, Input};

use crate::engine::{Engine, Event, Players, Preview, Slots, StopReason, Watcher};
use crate::hooks;

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("Enable at least one player first.")]
    NoPlayers,
    #[error("The ViGEmBus driver is not installed. Install it in Settings.")]
    NoDriver,
    #[error(
        "The ViGEmBus driver does not work with this app. Uninstall it in Settings, then install it again."
    )]
    WrongDriver,
    #[error("The ViGEmBus driver did not answer. Restart Windows and try again.")]
    NoAnswer,
    #[error("The ViGEmBus driver reported a problem: {0}.")]
    Driver(vigem_client::Error),
    #[error("Windows did not let the app read the keyboard and mouse: {0}")]
    Hooks(#[from] windows::core::Error),
}

impl From<vigem_client::Error> for Error {
    fn from(error: vigem_client::Error) -> Self {
        match error {
            vigem_client::Error::BusNotFound => Self::NoDriver,
            vigem_client::Error::BusVersionMismatch => Self::WrongDriver,
            error => Self::Driver(error),
        }
    }
}

/// Windows may need a while for a controller that it never saw before.
const START_LIMIT: Duration = Duration::from_secs(60);

pub struct Config {
    /// The profile of each player who takes part.
    pub players: Players,
    pub block_keys: bool,
}

impl Config {
    fn mapped(&self) -> HashSet<Input> {
        self.players
            .iter()
            .flatten()
            .flat_map(|player| player.inputs())
            .collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Status {
    pub running: bool,
    /// The XInput place of each player, from 0 to 3, once Windows has chosen it.
    pub slots: [Option<u32>; PLAYERS],
    /// Why the emulation did not start, or stopped by itself.
    pub error: Option<String>,
}

pub enum Notice {
    Status(Status),
    Preview(Preview),
    /// A player switched the left stick to the D-pad, or back.
    Switched {
        player: usize,
        is_dpad: bool,
    },
}

type Notify = Arc<dyn Fn(Notice) + Send + Sync>;

struct Reporter {
    status: Arc<Mutex<Status>>,
    notify: Notify,
}

impl Reporter {
    fn set(&self, status: Status) {
        *lock(&self.status) = status.clone();
        (self.notify)(Notice::Status(status));
    }
}

impl Watcher for Reporter {
    fn slots(&self, slots: Slots) {
        self.set(Status {
            running: true,
            slots,
            error: None,
        });
    }

    fn preview(&self, preview: Preview) {
        (self.notify)(Notice::Preview(preview));
    }

    fn switched(&self, player: usize, is_dpad: bool) {
        (self.notify)(Notice::Switched { player, is_dpad });
    }
}

pub struct Emulator {
    /// Held during a start or a stop, so that they never overlap.
    engine: Mutex<Option<JoinHandle<()>>>,
    status: Arc<Mutex<Status>>,
    notify: Notify,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Emulator {
    /// `notify` is called from another thread, and must not wait for this emulator.
    pub fn new(notify: impl Fn(Notice) + Send + Sync + 'static) -> Self {
        Self {
            engine: Mutex::default(),
            status: Arc::default(),
            notify: Arc::new(notify),
        }
    }

    pub fn status(&self) -> Status {
        lock(&self.status).clone()
    }

    /// Does nothing if the emulation already runs, and then does not ask for `config`. Gives false
    /// if it failed, and then the reason is in the status.
    pub fn start(&self, config: impl FnOnce() -> Config) -> bool {
        let started = self.try_start(config);
        if let Err(error) = &started {
            self.reporter().set(Status {
                error: Some(error.to_string()),
                ..Status::default()
            });
        }
        started.is_ok()
    }

    fn reporter(&self) -> Reporter {
        Reporter {
            status: Arc::clone(&self.status),
            notify: Arc::clone(&self.notify),
        }
    }

    fn try_start(&self, config: impl FnOnce() -> Config) -> Result<(), Error> {
        let mut engine = lock(&self.engine);
        if hooks::is_attached() {
            return Ok(());
        }
        // It may have stopped by itself, and still be unplugging its controllers.
        if let Some(thread) = engine.take() {
            let _ = thread.join();
        }
        let config = config();
        if config.players.iter().all(Option::is_none) {
            return Err(Error::NoPlayers);
        }

        let reporter = self.reporter();
        let (ready, started) = mpsc::sync_channel(0);
        let thread = thread::spawn(move || {
            let mapped = config.mapped();
            let (sender, events) = mpsc::channel();
            let engine = Engine::start(config.players)
                .map_err(Error::from)
                .and_then(|engine| {
                    Ok(hooks::attach(sender, mapped, config.block_keys).map(|()| engine)?)
                });
            let mut engine = match engine {
                Ok(engine) => engine,
                Err(error) => {
                    let _ = ready.send(Err(error));
                    return;
                }
            };
            // Before the answer, so that the window never shows a start without its result.
            reporter.slots(engine.slots());
            let reason = match ready.send(Ok(())) {
                Ok(()) => engine.run(&events, &reporter),
                // This took too long, and nobody waits for it any more.
                Err(_) => StopReason::Asked,
            };
            // Give the keys back first. Unplugging the controllers takes a moment.
            hooks::detach();
            drop(engine);
            let error = match reason {
                StopReason::Asked => None,
                StopReason::Failed(error) => Some(Error::from(error).to_string()),
            };
            reporter.set(Status {
                error,
                ..Status::default()
            });
        });

        match started.recv_timeout(START_LIMIT) {
            Ok(Ok(())) => {
                *engine = Some(thread);
                Ok(())
            }
            Ok(Err(error)) => Err(error),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => Err(Error::NoAnswer),
        }
    }

    /// Applies new settings if the emulation runs. `config` is asked for after a start or a stop
    /// that is under way, because that may change which players take part.
    pub fn update(&self, config: impl FnOnce() -> Config) {
        let _engine = lock(&self.engine);
        let config = config();
        if config.players.iter().all(Option::is_none) {
            hooks::stop_engine();
            return;
        }
        let mapped = config.mapped();
        hooks::reconfigure(
            Event::Players(Box::new(config.players)),
            mapped,
            config.block_keys,
        );
    }

    /// Returns when all controllers are unplugged.
    pub fn stop(&self) {
        let mut engine = lock(&self.engine);
        if let Some(thread) = engine.take() {
            hooks::stop_engine();
            let _ = thread.join();
        }
    }

    /// Waits for the next keys or mouse buttons that are pressed together, and hides them from
    /// everything else. Gives nothing after Esc, after `timeout`, or when the recording is
    /// cancelled.
    pub fn record(&self, timeout: Duration) -> windows::core::Result<Option<Combo>> {
        let (sender, pressed) = mpsc::channel();
        let id = hooks::start_recording(sender)?;
        let combo: Option<Combo> = pressed.recv_timeout(timeout).ok();
        if let Some(combo) = &combo {
            // Without the hooks, the releases would reach the window and act as a click.
            let end = Instant::now() + Duration::from_secs(2);
            let is_held = || combo.inputs().iter().any(|input| hooks::is_held(*input));
            while is_held() && Instant::now() < end {
                thread::sleep(Duration::from_millis(5));
            }
        }
        hooks::stop_recording(Some(id));
        Ok(combo.filter(|combo| !combo.inputs().contains(&ESCAPE)))
    }

    pub fn cancel_recording(&self) {
        hooks::stop_recording(None);
    }
}
