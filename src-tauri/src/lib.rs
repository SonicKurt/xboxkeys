#[cfg(not(windows))]
compile_error!(
    "xboxkeys works only on Windows. On another system, use `pnpm build:win` or `pnpm check:win`."
);

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod commands;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod watch;

#[cfg(windows)]
pub use app::run;
