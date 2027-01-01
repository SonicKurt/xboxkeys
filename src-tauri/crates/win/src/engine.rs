//! Runs the controllers: takes input from the hooks and keeps the pads up to date.

use std::collections::HashSet;
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use vigem_client::Client;
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThread, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
    PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
    PROCESS_POWER_THROTTLING_STATE, ProcessPowerThrottling, SetProcessInformation,
    SetThreadPriority, THREAD_PRIORITY_HIGHEST,
};
use xboxkeys_core::PLAYERS;
use xboxkeys_core::input::{Input, WheelDirection};
use xboxkeys_core::mapper::{Mapper, MouseSpeed, PadState};
use xboxkeys_core::profile::{MouseStick, Profile};
use xboxkeys_core::wheel::WheelPulse;

use crate::mouse;
use crate::pads::Pad;

/// How often sticks follow the mouse.
const TICK: Duration = Duration::from_millis(4);
/// How often the window shows what the controllers do.
const PREVIEW: Duration = Duration::from_millis(33);
const FIND_SLOT: Duration = Duration::from_millis(250);
const IDLE: Duration = Duration::from_secs(1);

pub type Players = [Option<Profile>; PLAYERS];
pub type Preview = [Option<PadState>; PLAYERS];
pub type Slots = [Option<u32>; PLAYERS];

pub enum Event {
    Input(Input, bool),
    Wheel(WheelDirection, i32),
    Players(Box<Players>),
    Stop(StopReason),
}

pub enum StopReason {
    Asked,
    Failed(vigem_client::Error),
}

/// What the engine tells the window.
pub trait Watcher {
    fn slots(&self, slots: Slots);
    fn preview(&self, preview: Preview);
    /// A player switched the left stick to the D-pad, or back.
    fn switched(&self, player: usize, is_dpad: bool);
}

pub struct Engine {
    client: Arc<Client>,
    players: Players,
    pads: [Option<Pad>; PLAYERS],
    held: HashSet<Input>,
    mappers: [Mapper; PLAYERS],
    wheel: [WheelPulse; 4],
    mouse: MouseSpeed,
    began: Instant,
    ticked: Instant,
    looked_for_slots: Instant,
    shown: Preview,
    shown_at: Instant,
    _timers: PreciseTimers,
}

impl Engine {
    /// Connects to the driver and plugs in a controller for each player.
    pub fn start(players: Players) -> Result<Self, vigem_client::Error> {
        let client = Arc::new(Client::connect()?);
        let now = Instant::now();
        let mut engine = Self {
            client,
            players: Default::default(),
            pads: Default::default(),
            held: HashSet::new(),
            mappers: Default::default(),
            wheel: Default::default(),
            mouse: MouseSpeed::default(),
            began: now,
            ticked: now,
            looked_for_slots: now,
            shown: Default::default(),
            shown_at: now,
            _timers: PreciseTimers::start(),
        };
        engine.set_players(players)?;
        Ok(engine)
    }

    fn set_players(&mut self, players: Players) -> Result<(), vigem_client::Error> {
        for (player, pad) in players.iter().zip(&mut self.pads) {
            match (player, &pad) {
                (Some(_), None) => *pad = Some(Pad::plug(&self.client)?),
                (None, Some(_)) => *pad = None,
                _ => {}
            }
        }
        self.players = players;
        Ok(())
    }

    pub fn run(&mut self, events: &Receiver<Event>, watcher: &impl Watcher) -> StopReason {
        let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
        mouse::take_movement();
        self.ticked = Instant::now();
        loop {
            // Each event reaches the pads on its own, so that a quick tap is never lost.
            match events.recv_timeout(self.next_wait()) {
                Ok(Event::Input(input, true)) => _ = self.held.insert(input),
                Ok(Event::Input(input, false)) => _ = self.held.remove(&input),
                Ok(Event::Wheel(direction, amount)) => self.wheel[direction as usize].turn(amount),
                Ok(Event::Players(players)) => {
                    if let Err(error) = self.set_players(*players) {
                        return StopReason::Failed(error);
                    }
                    watcher.slots(self.slots());
                }
                Ok(Event::Stop(reason)) => return reason,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return StopReason::Asked,
            }
            if let Err(error) = self.update(watcher) {
                return StopReason::Failed(error);
            }
        }
    }

    fn uses_mouse(&self) -> bool {
        self.players
            .iter()
            .flatten()
            .any(|player| player.tuning.mouse_stick != MouseStick::None)
    }

    fn next_wait(&self) -> Duration {
        let pads = || self.pads.iter().flatten();
        if self.uses_mouse()
            || self.wheel.iter().any(WheelPulse::is_busy)
            || self.mappers.iter().any(Mapper::is_busy)
        {
            TICK
        } else if self.is_preview_old() || pads().any(Pad::is_behind) {
            PREVIEW
        } else if pads().any(|pad| pad.slot.is_none()) {
            FIND_SLOT
        } else {
            IDLE
        }
    }

    fn update(&mut self, watcher: &impl Watcher) -> Result<(), vigem_client::Error> {
        let now = Instant::now();
        let (dx, dy) = mouse::take_movement();
        self.mouse.advance(dx, dy, now - self.ticked);
        self.ticked = now;

        let time = now - self.began;
        let wheel = self.wheel.each_mut().map(|pulse| pulse.is_down(time));
        let is_held = |input| match input {
            Input::Wheel(direction) => wheel[direction as usize],
            input => self.held.contains(&input),
        };
        for (index, ((player, pad), mapper)) in self
            .players
            .iter()
            .zip(&mut self.pads)
            .zip(&mut self.mappers)
            .enumerate()
        {
            if let (Some(player), Some(pad)) = (player, pad) {
                let was_dpad = mapper.stick_is_dpad();
                pad.send(mapper.update(player, is_held, self.mouse, time))?;
                if mapper.stick_is_dpad() != was_dpad {
                    watcher.switched(index, !was_dpad);
                }
            } else {
                *mapper = Mapper::default();
            }
        }

        if now - self.looked_for_slots >= FIND_SLOT {
            self.looked_for_slots = now;
            let found = self
                .pads
                .iter_mut()
                .flatten()
                .filter_map(|pad| pad.find_slot().then_some(()));
            if found.count() > 0 {
                watcher.slots(self.slots());
            }
        }
        if self.is_preview_old() && now - self.shown_at >= PREVIEW {
            self.shown = self.preview();
            self.shown_at = now;
            watcher.preview(self.shown);
        }
        Ok(())
    }

    pub fn slots(&self) -> Slots {
        self.pads
            .each_ref()
            .map(|pad| pad.as_ref().and_then(|pad| pad.slot))
    }

    fn preview(&self) -> Preview {
        self.pads
            .each_ref()
            .map(|pad| pad.as_ref().map(|pad| pad.state()))
    }

    fn is_preview_old(&self) -> bool {
        self.preview() != self.shown
    }
}

/// Keeps short waits short while it exists, also when the window is hidden behind a game.
struct PreciseTimers;

impl PreciseTimers {
    fn start() -> Self {
        // A mask with a cleared state switches the savings off.
        let state = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED
                | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
            StateMask: 0,
        };
        unsafe {
            // Older versions of Windows do not know this, and do not need it.
            let _ = SetProcessInformation(
                GetCurrentProcess(),
                ProcessPowerThrottling,
                (&raw const state).cast::<c_void>(),
                size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
            );
            timeBeginPeriod(1);
        }
        Self
    }
}

impl Drop for PreciseTimers {
    fn drop(&mut self) {
        unsafe { timeEndPeriod(1) };
    }
}
