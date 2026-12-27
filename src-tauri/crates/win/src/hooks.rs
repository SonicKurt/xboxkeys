//! Sees every key and mouse button before other programs do, and hides the mapped ones.
//!
//! The hooks exist only while the emulation runs or a key is being recorded. Windows waits for
//! them on every key press, and drops them if they are slow, so they only look things up and
//! pass the input on to the engine.

use std::collections::HashSet;
use std::sync::mpsc::{self, Sender};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    GetCurrentProcessId, GetCurrentThread, GetCurrentThreadId, SetThreadPriority,
    THREAD_PRIORITY_TIME_CRITICAL,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MAPVK_VK_TO_VSC_EX, MAPVK_VSC_TO_VK_EX, MapVirtualKeyW, VK_LBUTTON,
    VK_MBUTTON, VK_PACKET, VK_RBUTTON, VK_XBUTTON1, VK_XBUTTON2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GA_ROOT, GetAncestor, GetForegroundWindow, GetMessageW,
    GetWindowThreadProcessId, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_UP, MSG,
    MSLLHOOKSTRUCT, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL,
    WH_MOUSE_LL, WM_INPUT, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP,
    WM_MOUSEHWHEEL, WM_MOUSEWHEEL, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_XBUTTONDOWN,
    WM_XBUTTONUP, WindowFromPoint,
};
use windows::core::Result;
use xboxkeys_core::combo::{Combo, Recorder};
use xboxkeys_core::gate::Gate;
use xboxkeys_core::input::{EXTENDED, Input, MouseButton, WheelDirection, known_keys};

use crate::engine::{Event, StopReason};
use crate::mouse::{self, MovementWindow};

struct Recording {
    id: u64,
    recorder: Recorder,
    result: Sender<Combo>,
}

#[derive(Default)]
struct State {
    gate: Gate,
    engine: Option<Sender<Event>>,
    recording: Option<Recording>,
    recordings: u64,
}

impl State {
    /// Passes an input to the recording, and ends that once it is complete.
    fn record(&mut self, listen: impl FnOnce(&mut Recorder) -> Option<Combo>) {
        if let Some(Recording {
            recorder, result, ..
        }) = &mut self.recording
            && let Some(combo) = listen(recorder)
        {
            let _ = result.send(combo);
            self.recording = None;
        }
    }
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
/// Always locked before `STATE`, never after it.
static THREAD: Mutex<Option<HookThread>> = Mutex::new(None);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Sends all input to the engine from now on.
pub fn attach(engine: Sender<Event>, mapped: HashSet<Input>, blocking: bool) -> Result<()> {
    {
        let mut state = lock(&STATE);
        state.engine = Some(engine);
        state.gate.configure(mapped, blocking);
    }
    install().inspect_err(|_| detach())
}

/// Stops sending input to the engine and stops hiding keys.
pub fn detach() {
    {
        let mut state = lock(&STATE);
        state.engine = None;
        state.gate.configure(HashSet::new(), false);
    }
    remove_if_unused();
}

pub fn is_attached() -> bool {
    lock(&STATE).engine.is_some()
}

/// Tells a running engine to end.
pub fn stop_engine() {
    if let Some(engine) = &lock(&STATE).engine {
        let _ = engine.send(Event::Stop(StopReason::Asked));
    }
}

/// Changes what a running engine and the hooks do, at the same moment.
pub fn reconfigure(event: Event, mapped: HashSet<Input>, blocking: bool) {
    let mut state = lock(&STATE);
    if let Some(engine) = &state.engine {
        let _ = engine.send(event);
        state.gate.configure(mapped, blocking);
    }
}

/// Hides what is pressed next, and sends it to `result` instead. Ends an earlier recording.
pub fn start_recording(result: Sender<Combo>) -> Result<u64> {
    let id = {
        let mut state = lock(&STATE);
        state.recordings += 1;
        let id = state.recordings;
        state.recording = Some(Recording {
            id,
            recorder: Recorder::default(),
            result,
        });
        id
    };
    install().inspect_err(|_| stop_recording(Some(id)))?;
    Ok(id)
}

/// Ends one recording, or whichever is running.
pub fn stop_recording(id: Option<u64>) {
    {
        let mut state = lock(&STATE);
        if id.is_none() || state.recording.as_ref().map(|it| it.id) == id {
            state.recording = None;
        }
    }
    remove_if_unused();
}

pub fn is_held(input: Input) -> bool {
    lock(&STATE).gate.is_held(input)
}

struct HookThread {
    id: u32,
    handle: JoinHandle<()>,
}

fn install() -> Result<()> {
    let mut thread = lock(&THREAD);
    if thread.is_some() {
        return Ok(());
    }
    lock(&STATE).gate.restart(pressed_now());
    let (ready, started) = mpsc::channel();
    let handle = thread::spawn(move || run(&ready));
    // The thread always answers, unless it panics. The app does not survive that.
    let id = started.recv().expect("the hook thread gave no answer")?;
    *thread = Some(HookThread { id, handle });
    Ok(())
}

fn remove_if_unused() {
    let mut thread = lock(&THREAD);
    {
        let state = lock(&STATE);
        if state.engine.is_some() || state.recording.is_some() {
            return;
        }
    }
    if let Some(HookThread { id, handle }) = thread.take() {
        let _ = unsafe { PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0)) };
        let _ = handle.join();
    }
}

struct Hook(HHOOK);

impl Drop for Hook {
    fn drop(&mut self) {
        let _ = unsafe { UnhookWindowsHookEx(self.0) };
    }
}

fn install_on_this_thread() -> Result<(Hook, Hook, MovementWindow)> {
    unsafe {
        let module = GetModuleHandleW(None)?.into();
        let keyboard = Hook(SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(on_key),
            Some(module),
            0,
        )?);
        let mouse = Hook(SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(on_mouse),
            Some(module),
            0,
        )?);
        Ok((keyboard, mouse, MovementWindow::new()?))
    }
}

fn run(ready: &Sender<Result<u32>>) {
    // All input on the computer waits for this thread.
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL) };
    let _hooks = match install_on_this_thread() {
        Ok(hooks) => hooks,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));

    let mut message = MSG::default();
    // Zero is WM_QUIT, and below zero is an error.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        if message.message == WM_INPUT {
            mouse::on_raw_input(message.lParam);
        }
        unsafe { DispatchMessageW(&message) };
    }
}

/// The result tells Windows to drop the input.
const HIDE: LRESULT = LRESULT(1);

unsafe extern "system" fn on_key(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if let Some(input) = key_input(event) {
            let pressed = !event.flags.contains(LLKHF_UP);
            let ours = || is_ours(unsafe { GetForegroundWindow() });
            if on_input(input, pressed, ours) {
                return HIDE;
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn on_mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let event = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        if on_mouse_event(wparam.0 as u32, event) {
            return HIDE;
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Gives true if the event must be hidden.
fn on_mouse_event(message: u32, event: &MSLLHOOKSTRUCT) -> bool {
    let data = (event.mouseData >> 16) as u16;
    let side = if data == 1 {
        MouseButton::Back
    } else {
        MouseButton::Forward
    };
    let (button, pressed) = match message {
        WM_LBUTTONDOWN => (MouseButton::Left, true),
        WM_LBUTTONUP => (MouseButton::Left, false),
        WM_RBUTTONDOWN => (MouseButton::Right, true),
        WM_RBUTTONUP => (MouseButton::Right, false),
        WM_MBUTTONDOWN => (MouseButton::Middle, true),
        WM_MBUTTONUP => (MouseButton::Middle, false),
        WM_XBUTTONDOWN => (side, true),
        WM_XBUTTONUP => (side, false),
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            let amount = i32::from(data as i16);
            let direction = match (message == WM_MOUSEWHEEL, amount > 0) {
                (true, true) => WheelDirection::Up,
                (true, false) => WheelDirection::Down,
                (false, true) => WheelDirection::Right,
                (false, false) => WheelDirection::Left,
            };
            return on_wheel(direction, amount.abs(), event.pt);
        }
        // Movement comes through here very often, and is never hidden.
        _ => return false,
    };
    on_input(Input::Mouse(button), pressed, || {
        is_ours(unsafe { WindowFromPoint(event.pt) })
    })
}

fn on_input(input: Input, pressed: bool, ours: impl Fn() -> bool) -> bool {
    let mut state = lock(&STATE);
    if pressed && !state.gate.is_held(input) && state.recording.is_some() {
        state.gate.hide(input);
        state.record(|recorder| recorder.press(input));
        return true;
    }
    if !pressed {
        state.record(|recorder| recorder.release(input));
    }
    let verdict = if pressed {
        state.gate.press(input, ours())
    } else {
        state.gate.release(input)
    };
    if let Some(engine) = &state.engine {
        if verdict.stop {
            let _ = engine.send(Event::Stop(StopReason::Asked));
        } else if verdict.changed {
            let _ = engine.send(Event::Input(input, pressed));
        }
    }
    verdict.block
}

fn on_wheel(direction: WheelDirection, amount: i32, at: POINT) -> bool {
    let input = Input::Wheel(direction);
    let mut state = lock(&STATE);
    if state.recording.is_some() {
        state.record(|recorder| recorder.press(input));
        return true;
    }
    if let Some(engine) = &state.engine {
        let _ = engine.send(Event::Wheel(direction, amount));
    }
    state.gate.blocks(input) && !is_ours(unsafe { WindowFromPoint(at) })
}

/// Whether a window belongs to xboxkeys. The web view inside runs as another program, so this
/// looks at the window around it.
fn is_ours(window: HWND) -> bool {
    let mut process = 0;
    unsafe {
        GetWindowThreadProcessId(GetAncestor(window, GA_ROOT), Some(&mut process));
        process == GetCurrentProcessId()
    }
}

fn key_input(event: &KBDLLHOOKSTRUCT) -> Option<Input> {
    const RIGHT_SHIFT: u16 = 0x36;
    const PAUSE: u16 = 0x45;

    // Text from another program, and not a key.
    if event.vkCode == u32::from(VK_PACKET.0) {
        return None;
    }
    let mut code = event.scanCode;
    if code == 0 {
        // Programs that imitate a keyboard, and some media keys, give only the virtual key.
        code = unsafe { MapVirtualKeyW(event.vkCode, MAPVK_VK_TO_VSC_EX) };
    } else if event.flags.contains(LLKHF_EXTENDED) {
        code |= u32::from(EXTENDED);
    }
    match u16::try_from(code).ok()? {
        0 => None,
        // Windows marks this key as extended here, but not everywhere else.
        code if code == EXTENDED | RIGHT_SHIFT => Some(Input::Key(RIGHT_SHIFT)),
        0xE11D => Some(Input::Key(PAUSE)),
        code if code <= 0xFF || code & 0xFF00 == EXTENDED => Some(Input::Key(code)),
        // The extra Ctrl that Windows adds to AltGr.
        _ => None,
    }
}

fn pressed_now() -> Vec<Input> {
    let is_down = |key: u32| key != 0 && unsafe { GetAsyncKeyState(key as i32) } < 0;
    let keys = known_keys()
        .filter(|code| is_down(unsafe { MapVirtualKeyW(u32::from(*code), MAPVK_VSC_TO_VK_EX) }))
        .map(Input::Key);
    let buttons = [
        (VK_LBUTTON, MouseButton::Left),
        (VK_RBUTTON, MouseButton::Right),
        (VK_MBUTTON, MouseButton::Middle),
        (VK_XBUTTON1, MouseButton::Back),
        (VK_XBUTTON2, MouseButton::Forward),
    ];
    let buttons = buttons
        .into_iter()
        .filter(|(key, _)| is_down(u32::from(key.0)))
        .map(|(_, button)| Input::Mouse(button));
    keys.chain(buttons).collect()
}
