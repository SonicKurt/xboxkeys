//! The command line, for scripts and shortcuts.

/// What the app was opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launch {
    /// Opened by hand.
    Window,
    /// `--tray`: only the icon in the tray.
    Tray,
    /// `--start`: turn the controllers on, without a window.
    Start,
    /// `--stop`: turn the controllers off, and leave the app open.
    Stop,
    /// `--quit`: turn the controllers off and close the app.
    Quit,
}

impl Launch {
    /// `--start` already means no window, so `--tray` adds nothing to the other options.
    pub fn from_arguments<T: AsRef<str>>(arguments: impl IntoIterator<Item = T>) -> Self {
        let options = arguments
            .into_iter()
            .filter_map(|argument| match argument.as_ref() {
                "--tray" => Some(Self::Tray),
                "--start" => Some(Self::Start),
                "--stop" => Some(Self::Stop),
                "--quit" => Some(Self::Quit),
                _ => None,
            });
        options
            .reduce(|one, two| if two == Self::Tray { one } else { two })
            .unwrap_or(Self::Window)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_are_recognized() {
        let launch = |options: &[&'static str]| {
            Launch::from_arguments([r"C:\xboxkeys.exe"].iter().chain(options))
        };
        assert_eq!(launch(&[]), Launch::Window);
        assert_eq!(launch(&["--tray"]), Launch::Tray);
        assert_eq!(launch(&["--start"]), Launch::Start);
        assert_eq!(launch(&["--stop"]), Launch::Stop);
        assert_eq!(launch(&["--quit"]), Launch::Quit);
        assert_eq!(launch(&["--unknown"]), Launch::Window);
        assert_eq!(launch(&["--tray", "--start"]), Launch::Start);
        assert_eq!(launch(&["--start", "--tray"]), Launch::Start);
    }
}
