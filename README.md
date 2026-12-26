# xboxkeys

Turns one keyboard and mouse into up to four virtual Xbox controllers on Windows 10 and 11 (64-bit).

- A tab for each player, with a button layout like the pad settings of RPCS3
- Profiles that you can create, rename, duplicate and delete, and use for any player
- Mapped keys act only as controller buttons. All other keys work normally.
- Mouse buttons, the wheel and mouse movement can be mapped too
- Runs in the system tray, and can be controlled from a script

## Install

1. Run `xboxkeys_<version>_x64-setup.exe`. It is not signed, so Windows may warn about it.
2. Open **Settings** and click **Install driver**. This downloads
   [ViGEmBus 1.22.0](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0), checks it, and installs it.
3. Choose the keys for each player, and click **Start**.

`Ctrl+Shift+F12` stops the controllers from anywhere.

Uninstalling xboxkeys leaves the driver in place. To remove it too, uninstall it in **Settings** first.

## Command line

| Option    | What it does                                      |
| --------- | ------------------------------------------------- |
| `--tray`  | Opens in the system tray, without a window        |
| `--start` | Turns the controllers on, without a window        |
| `--stop`  | Turns the controllers off, and leaves the app open |
| `--quit`  | Turns the controllers off and closes the app      |

These also work when the app is already open: the running copy does what the option says. If `--start` fails,
for example because the driver is missing, the window opens and shows why.

An AutoHotkey v2 script that turns the controllers on for one game:

```ahk
#Requires AutoHotkey v2.0

app := EnvGet("LocalAppData") "\xboxkeys\xboxkeys.exe"
game := "C:\Games\MyGame\game.exe"

Run('"' app '" --start')

; Many games look for controllers only when they start, so wait for the first one.
giveUp := A_TickCount + 30000
while GetKeyState("1JoyName") = "" && A_TickCount < giveUp
    Sleep(100)

RunWait('"' game '"')
Run('"' app '" --stop')
```

## Limits

- Many keyboards report only a few keys at the same time. Four players on one keyboard reach that quickly.
- Windows shows games at most four controllers. Real Xbox controllers count too.
- If a game runs as administrator, xboxkeys must do so too, or Windows hides the keys from it.
- ViGEmBus gets no more updates since November 2023.

## Development

The app itself runs only on Windows. The installer can be built on a Mac:

```sh
brew install makensis llvm lld && cargo install --locked cargo-xwin   # once
pnpm install
pnpm build:win    # src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/
```

| Command          | What it does                                     |
| ---------------- | ------------------------------------------------ |
| `pnpm typecheck` | Checks the interface                             |
| `pnpm test:rust` | Tests the logic that does not need Windows       |
| `pnpm check:win` | Checks all Rust code for Windows                 |
| `pnpm icon`      | Makes every icon size from the drawings          |

- `src/`: the interface, in Vue with shadcn-vue
- `src-tauri/crates/core`: profiles, key blocking rules, and the step from keys to controller state
- `src-tauri/crates/win`: keyboard and mouse hooks, the virtual controllers, and the driver
- `src-tauri/src`: window, tray, command line, and the commands for the interface

## Test on Windows

1. Install the driver in **Settings**. The badge says **Ready**.
2. Enable four players and click **Start**. `joy.cpl` lists four controllers.
3. Type in Notepad. Mapped keys do nothing there, and other keys work. Turn **Block keys** off, and all keys type.
4. Press `Ctrl+Shift+F12`. The controllers disappear.
5. Set mouse movement to the right stick, start, and move the mouse. The drawing follows.
6. Close the window. The tray icon stays, and the controllers stay on.
7. Run each command line option, with the app open and with it closed.
8. Turn on **Start with Windows** and **Open in the system tray**, and sign in again.
9. Uninstall the driver in **Settings**. The badge says **Not installed**.
