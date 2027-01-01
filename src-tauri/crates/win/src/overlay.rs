//! Shows short messages on top of games.
//!
//! This is a normal window above all others, and nothing is loaded into the game. So it cannot
//! cover a game that has the screen for itself ("exclusive fullscreen").
//!
//! A message is never worth a problem, so errors only mean that it does not show.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BLENDFUNCTION, CLIP_DEFAULT_PRECIS, CreateCompatibleBitmap,
    CreateCompatibleDC, CreateFontW, DC_BRUSH, DEFAULT_CHARSET, DEFAULT_PITCH, DRAW_TEXT_FORMAT,
    DT_CALCRECT, DT_NOPREFIX, DT_WORDBREAK, DeleteDC, DeleteObject, DrawTextW, FW_NORMAL,
    FW_SEMIBOLD, FillRect, GetDC, GetMonitorInfoW, GetStockObject, HBRUSH, HDC, HGDIOBJ, HMONITOR,
    MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow, OUT_DEFAULT_PRECIS, ReleaseDC,
    SelectObject, SetBkMode, SetDCBrushColor, SetTextColor, TRANSPARENT,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{
    QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, GetForegroundWindow, HWND_TOPMOST, MSG,
    PM_REMOVE, PeekMessageW, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SetWindowPos, ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WS_DISABLED, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Result, w};
use xboxkeys_core::announce::{Display, Message, Scene};

/// Sizes at 100% scaling.
const WIDTH: i32 = 320;
const MARGIN: i32 = 24;
const PADDING: i32 = 14;
const STRIPE: i32 = 4;
const GAP: i32 = 2;
const TITLE_SIZE: i32 = 16;
const TEXT_SIZE: i32 = 14;

/// A little of the game stays visible behind it.
const MOST_OPAQUE: f32 = 240.0;
/// How often it goes back on top, because games put themselves there too.
const RAISE_EVERY: Duration = Duration::from_millis(250);

const BACKGROUND: COLORREF = rgb(0x18, 0x1B, 0x20);
const TITLE: COLORREF = rgb(0xFF, 0xFF, 0xFF);
const TEXT: COLORREF = rgb(0xC4, 0xC9, 0xD1);
const GREEN: COLORREF = rgb(0x22, 0xC5, 0x5E);
const GRAY: COLORREF = rgb(0x8B, 0x93, 0x9F);
const RED: COLORREF = rgb(0xEF, 0x44, 0x44);

const fn rgb(red: u8, green: u8, blue: u8) -> COLORREF {
    COLORREF(u32::from_le_bytes([red, green, blue, 0]))
}

pub struct Overlay(Sender<Message>);

impl Overlay {
    pub fn new() -> Self {
        let (sender, messages) = mpsc::channel();
        thread::spawn(move || run(&messages));
        Self(sender)
    }

    /// May be called from any thread, and does not wait.
    pub fn show(&self, message: Message) {
        let _ = self.0.send(message);
    }
}

impl Default for Overlay {
    fn default() -> Self {
        Self::new()
    }
}

fn run(messages: &Receiver<Message>) {
    let mut display = Display::default();
    // The window exists only while there is something to show.
    let mut card: Option<Card> = None;
    loop {
        match messages.recv_timeout(display.next_wait()) {
            Ok(message) => display.show(Instant::now(), message, scene),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        match display.step(Instant::now(), scene) {
            Some((message, opacity)) => {
                if card.is_none() {
                    card = Card::new().ok();
                }
                if let Some(card) = &mut card {
                    let _ = card.show(message, opacity);
                }
            }
            None => card = None,
        }
        answer_windows();
    }
}

fn scene() -> Scene {
    let (window, state) = unsafe { (GetForegroundWindow(), SHQueryUserNotificationState()) };
    Scene {
        window: window.0 as isize,
        is_fullscreen: matches!(state, Ok(QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN)),
    }
}

/// Windows thinks that a window hangs if its thread does not do this.
fn answer_windows() {
    let mut message = MSG::default();
    unsafe {
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&message);
        }
    }
}

/// The window, and what it shows.
struct Card {
    window: HWND,
    shown: Option<Shown>,
    raised: Instant,
}

#[derive(PartialEq)]
struct Shown {
    message: Message,
    monitor: HMONITOR,
    opacity: u8,
}

impl Card {
    fn new() -> Result<Self> {
        let window = unsafe {
            CreateWindowExW(
                // The mouse goes through it, and it never takes the focus from the game.
                WS_EX_TOPMOST
                    | WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW,
                w!("STATIC"),
                None,
                // The hooks look for the window under the mouse, and do not block buttons over
                // xboxkeys itself. Windows leaves out disabled windows there.
                WS_POPUP | WS_DISABLED,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )?
        };
        Ok(Self {
            window,
            shown: None,
            raised: Instant::now(),
        })
    }

    fn show(&mut self, message: &Message, opacity: f32) -> Result<()> {
        let is_first = self.shown.is_none();
        let must_raise = self.raised.elapsed() >= RAISE_EVERY;
        // The game may open on another monitor than the window before it.
        let monitor = match &self.shown {
            Some(shown) if !must_raise => shown.monitor,
            _ => unsafe { MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY) },
        };
        let shown = Shown {
            message: message.clone(),
            monitor,
            opacity: (opacity * MOST_OPAQUE) as u8,
        };
        if self.shown.as_ref() != Some(&shown) {
            self.draw(&shown)?;
            self.shown = Some(shown);
        }
        if is_first {
            let _ = unsafe { ShowWindow(self.window, SW_SHOWNOACTIVATE) };
        }
        if must_raise {
            self.raised = Instant::now();
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            unsafe { SetWindowPos(self.window, Some(HWND_TOPMOST), 0, 0, 0, 0, flags)? };
        }
        Ok(())
    }

    fn draw(&self, shown: &Shown) -> Result<()> {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        unsafe { GetMonitorInfoW(shown.monitor, &mut info).ok()? };
        let scale = Scale::of(shown.monitor)?;
        let picture = Picture::new(&shown.message, scale)?;
        let corner = POINT {
            x: info.rcMonitor.right - scale.apply(MARGIN) - picture.size.cx,
            y: info.rcMonitor.top + scale.apply(MARGIN),
        };
        let blend = BLENDFUNCTION {
            SourceConstantAlpha: shown.opacity,
            ..Default::default()
        };
        unsafe {
            UpdateLayeredWindow(
                self.window,
                None,
                Some(&corner),
                Some(&picture.size),
                Some(picture.canvas.0),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
    }
}

impl Drop for Card {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.window) };
    }
}

/// The scaling of a monitor, in dots per inch.
#[derive(Clone, Copy)]
struct Scale(i32);

impl Scale {
    fn of(monitor: HMONITOR) -> Result<Self> {
        let (mut x, mut y) = (0, 0);
        unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y)? };
        Ok(Self(x as i32))
    }

    fn apply(self, size: i32) -> i32 {
        size * self.0 / 96
    }
}

/// Something to draw on.
struct Canvas(HDC);

impl Drop for Canvas {
    fn drop(&mut self) {
        let _ = unsafe { DeleteDC(self.0) };
    }
}

/// A font or a bitmap.
struct Object(HGDIOBJ);

impl Drop for Object {
    fn drop(&mut self) {
        let _ = unsafe { DeleteObject(self.0) };
    }
}

struct Picture {
    /// Must be dropped first, because Windows does not delete objects that are in use.
    canvas: Canvas,
    _objects: [Object; 3],
    size: SIZE,
}

impl Picture {
    fn new(message: &Message, scale: Scale) -> Result<Self> {
        let title_font = font(scale.apply(TITLE_SIZE), FW_SEMIBOLD.0 as i32);
        let text_font = font(scale.apply(TEXT_SIZE), FW_NORMAL.0 as i32);
        let (mut title, mut text) = (utf16(&message.title()), utf16(&message.text()));
        let padding = scale.apply(PADDING);
        let left = scale.apply(STRIPE) + padding;
        let width = scale.apply(WIDTH);

        let screen = unsafe { GetDC(None) };
        let canvas = Canvas(unsafe { CreateCompatibleDC(Some(screen)) });
        let write = |words: &mut [u16], font: &Object, color, top, format| {
            let mut area = RECT {
                left,
                top,
                right: width - padding,
                bottom: top,
            };
            if !words.is_empty() {
                let format = DT_WORDBREAK | DT_NOPREFIX | format;
                unsafe {
                    SelectObject(canvas.0, font.0);
                    SetTextColor(canvas.0, color);
                    // Measures first. Without the right height, the words would be cut off.
                    DrawTextW(canvas.0, words, &mut area, format | DT_CALCRECT);
                    if !format.contains(DT_CALCRECT) {
                        DrawTextW(canvas.0, words, &mut area, format);
                    }
                }
            }
            area.bottom
        };
        let mut write_all = |format: DRAW_TEXT_FORMAT| {
            let below = write(&mut title, &title_font, TITLE, padding, format);
            if text.is_empty() {
                return below + padding;
            }
            let top = below + scale.apply(GAP);
            write(&mut text, &text_font, TEXT, top, format) + padding
        };

        let height = write_all(DT_CALCRECT);
        let bitmap = unsafe {
            let bitmap = Object(CreateCompatibleBitmap(screen, width, height).into());
            ReleaseDC(None, screen);
            SelectObject(canvas.0, bitmap.0);
            SetBkMode(canvas.0, TRANSPARENT);
            bitmap
        };
        fill(&canvas, width, height, BACKGROUND);
        fill(&canvas, scale.apply(STRIPE), height, stripe(message));
        write_all(DRAW_TEXT_FORMAT(0));
        Ok(Self {
            canvas,
            _objects: [bitmap, title_font, text_font],
            size: SIZE {
                cx: width,
                cy: height,
            },
        })
    }
}

fn stripe(message: &Message) -> COLORREF {
    match message {
        Message::Online { .. } | Message::Switched { .. } => GREEN,
        Message::Off => GRAY,
        Message::Failed(_) => RED,
    }
}

/// Fills from the top left corner.
fn fill(canvas: &Canvas, width: i32, height: i32, color: COLORREF) {
    let area = RECT {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    unsafe {
        SetDCBrushColor(canvas.0, color);
        FillRect(canvas.0, &area, HBRUSH(GetStockObject(DC_BRUSH).0));
    }
}

fn font(size: i32, weight: i32) -> Object {
    let font = unsafe {
        CreateFontW(
            // Below zero is the size of the letters, without the space above them.
            -size,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            u32::from(DEFAULT_PITCH.0),
            w!("Segoe UI"),
        )
    };
    Object(font.into())
}

fn utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}
