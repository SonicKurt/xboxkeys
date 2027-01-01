<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="112" alt="" />
</p>

<h1 align="center">xboxkeys</h1>

<p align="center">Play with one keyboard and mouse as up to four Xbox controllers on Windows.</p>

> [!WARNING]
> **Use xboxkeys at your own risk.** It installs a driver, reads your keyboard and mouse, and acts as a game
> controller. There is no warranty and [no support](#no-support). Nobody but you is responsible for what happens to your
> computer, your data or your game accounts. Read [Risks](#risks) before you install it.

xboxkeys makes virtual Xbox 360 controllers, and presses their buttons when you press keys. Games see normal
controllers, so this also works for games that support only controllers, and for local multiplayer on one keyboard.

## Contents

- [Features](#features)
- [Risks](#risks)
- [No support](#no-support)
- [Requirements](#requirements)
- [Install](#install)
- [Set up your keys](#set-up-your-keys)
- [Start with a game](#start-with-a-game)
- [Settings](#settings)
- [Use it from a script](#use-it-from-a-script)
- [Problems and solutions](#problems-and-solutions)
- [Privacy](#privacy)
- [Uninstall](#uninstall)
- [Development](#development)
- [Credits and licenses](#credits-and-licenses)

## Features

- **Up to four players**, with a tab for each one.
- **A controller layout** like the pad settings of the RPCS3 emulator. Click a button, press a key, done. A drawing of
  the controller shows live what each one does.
- **Profiles** that you can create, rename, duplicate and delete, and use for any player.
- **Key blocking.** A mapped key acts only as a controller button, and the game does not also see the key. All other
  keys work normally. You can turn this off.
- **Combinations.** Two or more keys together can press another button, for example when a joystick has too few.
- **Mouse support.** Map the mouse buttons and the wheel, or let mouse movement control a stick.
- **Fine tuning** of stick range, trigger range, mouse sensitivity and deadzone. A limiter key pushes the sticks only
  part of the way, for example to walk.
- **Starts with your games.** The controllers can turn on by themselves when a Steam game or an emulator opens, and off
  when it closes. More than 30 emulators are ready to add, and you can add any other program.
- **Notifications over the game.** They show when the controllers turn on or off, and when a player switches the left
  stick.
- **System tray.** The app can start with Windows, open without a window, and keep running when you close it.
- **Command line options** to turn the controllers on and off from AutoHotkey, a shortcut or a batch file.
- **Driver included.** Install and uninstall it on the settings page, without internet.

## Risks

xboxkeys is provided "as is", without warranty of any kind. You decide whether to use it, and you accept the
consequences. In particular:

- **Your game account.** Some online games and anti-cheat systems do not allow virtual controllers or programs that
  change input. Using xboxkeys with them may get you kicked or banned. Check the rules of the game first. When in
  doubt, do not use it online. If you let Steam games turn the controllers on, this covers **every** Steam game until
  you switch it off in the list, so do that for your online games first.
- **The driver.** xboxkeys needs ViGEmBus, a driver made by someone else. Its developer retired it in November 2023, so
  it gets **no more fixes, not even for security problems**, and a future version of Windows may stop it from working.
  Drivers run with full access to Windows, and a faulty one can crash the computer.
- **Blocked keys.** While the controllers are on, mapped keys do not reach other programs. Remember
  <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F12</kbd>: it turns the controllers off from anywhere.
- **No signature.** The xboxkeys installer has no code signing certificate, so Windows cannot tell you who made it. Get
  it only from the [Releases page](https://github.com/SonicKurt/xboxkeys/releases).
- **An early version.** Expect mistakes. Save your work before you try it, and consider making a
  [restore point](https://support.microsoft.com/windows/system-protection-e9126e6e-fa64-4f5f-874d-9db90e57645a)
  before you install the driver.

If you do not accept these risks, do not install xboxkeys.

## No support

You are on your own with this app. There is no help with installing it, setting it up, or making it work with a game,
and there are no promises about fixes, new features or updates. Please do not ask for help in an issue, by email or
anywhere else. Such requests are closed or stay unanswered.

[Problems and solutions](#problems-and-solutions) is all the help there is.

## Requirements

- Windows 10 or 11, 64-bit, on an Intel or AMD processor
- Administrator rights, only to install or uninstall the driver
- Microsoft Edge WebView2, which is part of Windows 11 and most Windows 10 computers. The installer downloads it if it
  is missing.

## Install

1. Download `xboxkeys_<version>_x64-setup.exe` from the [Releases page](https://github.com/SonicKurt/xboxkeys/releases), and run it.
2. Windows may show "Windows protected your PC", because the installer is not signed. If you accept that, choose
   **More info**, and then **Run anyway**.
3. Open xboxkeys, go to **Settings**, and click **Install driver**. Windows asks for permission.
4. When the driver says **Ready**, go to **Players**, choose your keys, and click **Start**.

To see whether it works, press <kbd>Win</kbd>+<kbd>R</kbd>, type `joy.cpl`, and press <kbd>Enter</kbd>. The list has
one controller for each enabled player.

<details>
<summary>Check the driver yourself</summary>

The driver installer is the unchanged file from the
[ViGEmBus 1.22.0 release](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0). xboxkeys compares its checksum
each time before it runs it. To compare it yourself, run this in PowerShell:

```powershell
Get-FileHash "$env:LocalAppData\xboxkeys\driver\ViGEmBus_1.22.0_x64_x86_arm64.exe"
```

The result must be:

```text
89220A7865076B342892F98865F3499FB7C4CFD673159E89D352C360FD014C6A
```

</details>

## Set up your keys

1. On the **Players** page, choose a player and turn on **Enabled**.
2. Choose a profile, or create one.
3. Click a controller button. Press the key or mouse button for it within five seconds.
4. Repeat this for the other buttons. Everything is saved automatically, also while the controllers are on.

| To do this                           | Do this                                         |
| ------------------------------------ | ----------------------------------------------- |
| Cancel                               | Press <kbd>Esc</kbd>                            |
| Use several keys together            | Click the button, press them together, and let go |
| Add a second key for the same button | <kbd>Shift</kbd>+click the button               |
| Clear a button                       | Right-click it                                  |
| Move a stick with the mouse          | Choose the stick under **Mouse movement**       |
| Go back to ready-made keys           | **Restore defaults**, then choose one of the two |

<kbd>Esc</kbd> cancels, so it cannot be mapped.

If two enabled players use the same key, a warning sign shows it. This is allowed, and one press then works for both.

### Combinations

With too few buttons, for example on a six-button joystick, let two of them together press a third one. Click **LB**,
press the two buttons at the same time, and let go. The buttons must reach Windows as keys or mouse buttons.

- While you hold the combination, only **LB** is pressed. The two buttons do nothing on their own.
- Press them at the same moment. If the second one comes more than 0.04 seconds later, the game sees the first one for a
  short time.
- Buttons that are part of a combination act 0.04 seconds later on their own, because xboxkeys waits for the other one.
  Choose buttons that do not need to be quick. All other buttons are as fast as before.
- Three or more also work. The largest combination that you hold wins.

### Use the left stick as a D-pad

The menus of some games accept only the D-pad. If your keys or your joystick are mapped to the left stick, you can
switch them to the D-pad and back during a game:

1. On the **Players** page, under **Sticks and triggers**, turn on **Switch left stick to D-pad**.
2. Click the button below it, press two or more buttons together, for example **Back** and **Y**, and let go.
3. In the game, press them together. Now the left stick keys press only the D-pad. Press them again to switch back.

- The game gets the stick or the D-pad, never both. xboxkeys cannot know which one a game needs, so you switch it.
- Each player switches only their own controller. It starts as the left stick each time the controllers turn on.
- A notification over the game shows what the stick is now.
- Mouse movement on the left stick does not change.

### Ready-made keys

New installations have the first set for Player 1 and the second set for Player 2. The profiles of Players 3 and 4
start empty. Only Player 1 is enabled at first.

| Controller     | WASD keys                                       | Arrows and numpad                                                   |
| -------------- | ----------------------------------------------- | ------------------------------------------------------------------- |
| Left stick     | <kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd> | Arrow keys                                                      |
| Right stick    | <kbd>I</kbd> <kbd>J</kbd> <kbd>K</kbd> <kbd>L</kbd> | Numpad <kbd>8</kbd> <kbd>4</kbd> <kbd>5</kbd> <kbd>6</kbd>      |
| D-pad          | <kbd>T</kbd> <kbd>F</kbd> <kbd>G</kbd> <kbd>H</kbd> | <kbd>Home</kbd> <kbd>Delete</kbd> <kbd>End</kbd> <kbd>Page Down</kbd> |
| A / B          | <kbd>Space</kbd> / <kbd>C</kbd>                 | Numpad <kbd>0</kbd> / <kbd>.</kbd>                                  |
| X / Y          | <kbd>Q</kbd> / <kbd>E</kbd>                     | Numpad <kbd>1</kbd> / <kbd>2</kbd>                                  |
| LB / RB        | <kbd>1</kbd> / <kbd>2</kbd>                     | Numpad <kbd>7</kbd> / <kbd>9</kbd>                                  |
| LT / RT        | Left <kbd>Shift</kbd> / <kbd>R</kbd>            | Numpad <kbd>3</kbd> / <kbd>Enter</kbd>                              |
| LS / RS press  | <kbd>Z</kbd> / <kbd>X</kbd>                     | Numpad <kbd>/</kbd> / <kbd>*</kbd>                                  |
| Back / Start   | <kbd>3</kbd> / <kbd>4</kbd>                     | Numpad <kbd>-</kbd> / <kbd>+</kbd>                                  |

Directions are in the order up, left, down, right. The names are for a US keyboard. On other keyboards, the keys in the
same places work, and the app shows their names.

## Start with a game

On the **Platforms** page, the controllers can turn on by themselves when a game opens, and off a few seconds after it
closes. All platforms are off at first.

| Platform                         | What turns the controllers on                                |
| -------------------------------- | ------------------------------------------------------------ |
| **Steam**                        | Any Steam game, except those that you switch off in the list |
| **Emulators and other programs** | One of its programs, for as long as it is open               |

To add an emulator, click **Add platform** and choose it from the list, for example Dolphin, PCSX2, RPCS3, RetroArch or
MAME. For anything else, click **Custom platform**, enter a name, and choose the `.exe` file. A platform can have several
programs. One that you add is on at once.

- Each platform has its own players and profiles, so Xemu can have four players and Steam only one. At first they are a
  copy of the **Players** page. Click a platform to change them.
- Games from other stores, such as Epic Games or GOG, need a custom platform with the `.exe` files of the games. Do not
  add the launcher. It stays open between games, and then so do the controllers.
- An emulator counts as open in its menus too, so mapped keys do not type there. Press
  <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F12</kbd> if you need them.
- Only the file name counts, not the folder. If an emulator in the list has another file name on your computer, choose
  **Edit** and add it.
- xboxkeys must be open to notice a game. The system tray is enough. In **Settings**, turn on **Start with Windows** and
  **Open in the system tray**, and you never have to think about it.
- It does not matter what opens the game, so this also works with frontends such as HyperSpin.
- If you stop the controllers during a game, they stay off until you open the game again.
- If you already turned the controllers on yourself, a game changes nothing, and they stay on when it closes.
- If the controllers cannot start, a notification shows the reason for a few seconds. The window does not open over your
  game. Click the tray icon to read the reason again.

Switch off the games that you play with keyboard and mouse. Otherwise the keys that you mapped, such as
<kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd>, stop working as keys in them.

Two things to know about Steam:

- The controllers appear just **after** the game opens. A game that looks for controllers only once may miss them. Click
  **Start** before you open such a game.
- xboxkeys knows only what Steam reports. Steam does not report some games, for example some with their own launcher. To
  check, run this in PowerShell while the game is open. The result `0` means that Steam does not report it:

  ```powershell
  (Get-ItemProperty HKCU:\Software\Valve\Steam).RunningAppID
  ```

## Settings

| Setting                                 | At first | What it does                                                                                     |
| --------------------------------------- | -------- | ------------------------------------------------------------------------------------------------ |
| **Controller driver**                   |          | Installs, uninstalls and checks ViGEmBus                                                         |
| **Start with Windows**                  | Off      | Opens xboxkeys when you sign in. The controllers stay off until you or a game turns them on.     |
| **Open in the system tray**             | Off      | Opens without a window                                                                           |
| **Keep running when I close the window** | On       | The app stays in the tray, and the controllers stay on                                           |
| **Block mapped keys**                   | On       | Mapped keys act only as controller buttons. It never blocks keys while the xboxkeys window is active. |
| **Show notifications over games**       | On       | Shows when the controllers turn on or off, and when a player switches the left stick             |
| **Theme**                               | Windows  | Light, dark, or the same as Windows                                                              |

Click the tray icon to open the window. Right-click it to start or stop the controllers, or to quit.

## Use it from a script

Start `xboxkeys.exe` with one of these options:

| Option    | What it does                                       |
| --------- | -------------------------------------------------- |
| `--tray`  | Opens in the system tray, without a window         |
| `--start` | Turns the controllers on, without a window         |
| `--stop`  | Turns the controllers off, and leaves the app open |
| `--quit`  | Turns the controllers off and closes the app       |

If xboxkeys is already open, the running copy does what the option says. `--start` uses the players and profiles that
you chose in the app. If it fails, for example because the driver is missing, the window opens and shows why.

The settings page has these commands with the full path, ready to copy. Normally that is
`%LocalAppData%\xboxkeys\xboxkeys.exe`.

### Example for AutoHotkey

This AutoHotkey v2 script turns the controllers on, starts a game, and turns them off when the game closes:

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

If the game has a launcher that closes early, the script turns the controllers off too soon. Wait for the game itself
instead, for example with `WinWait` and `WinWaitClose`.

## Problems and solutions

This list is for you to solve problems yourself. There is [no support](#no-support) beyond it.

**My keys do not work any more.**
The controllers are on, and those keys are mapped. Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F12</kbd>.

**The driver is not responding.**
Restart Windows. If that does not help, uninstall the driver in **Settings** and install it again.

**A game does not turn the controllers on.**
Check that xboxkeys is open in the system tray, and that the platform and the game are on under **Platforms**. The page
shows which game it sees. For Steam, also read [Start with a game](#start-with-a-game).

**The game does not see a controller.**
Click **Start** before you open the game, because many games look for controllers only once. Check with `joy.cpl`
whether Windows lists it.

**The controller works in Windows, but my keys do nothing in the game.**
The game may run as administrator. Windows then hides its input from normal programs. Run xboxkeys as administrator
too.

**Some keys do not work when several are held.**
Many keyboards can report only a few keys at the same time, and four players reach that quickly. Try keys that are
further apart, or a keyboard with "n-key rollover".

**No notifications show over my game.**
Set the game or the emulator to borderless or windowed. In exclusive fullscreen, a game has the screen for itself, and
xboxkeys does not load anything into games to get around that. Also check **Show notifications over games** in
**Settings**.

**The joystick does nothing in a menu.**
The menu may accept only the D-pad. See [Use the left stick as a D-pad](#use-the-left-stick-as-a-d-pad).

**The game sees fewer than four controllers, or the players are mixed up.**
Windows shows games at most four Xbox controllers, and real ones count too. Unplug them, then stop and start. The
**Players** page shows which controller each player is.

**Small mouse movements do nothing.**
Raise **Deadzone** under **Mouse movement**. Many games ignore small movements of a stick.

**My antivirus program warns about xboxkeys.**
The app reads the keyboard for the whole system and comes with a driver installer. Security programs look for exactly
that. The full source code is here, so you can check it or build the app yourself. Do not turn off your antivirus
program for an app that you do not trust.

## Privacy

- While the controllers are on, or while you choose a key, xboxkeys sees all keys and mouse buttons. That is how it
  works. It never stores or sends them.
- If you turn on a platform, xboxkeys reads the names of the running programs, and which game Steam reports as running.
  The **Platforms** page also reads the names of your installed games from the files of Steam. It stores only the
  numbers of the games that you switch off.
- The app does not collect data and does not connect to the internet.
- Your profiles and settings are in `%AppData%\dev.xboxkeys.desktop`.

## Uninstall

1. To remove the driver too, open **Settings** in xboxkeys and click **Uninstall driver**. Do this first, because
   uninstalling the app leaves the driver in place. Other apps, such as DS4Windows, may need the same driver.
2. Uninstall xboxkeys in the settings of Windows, under **Apps**.

If the app is already gone, uninstall **ViGEm Bus Driver** in the same list.

## Development

xboxkeys uses [Tauri 2](https://tauri.app), Rust, [Vue 3](https://vuejs.org), Vue Router, Tailwind CSS and
[shadcn-vue](https://www.shadcn-vue.com). The app runs only on Windows, but its installer can be built on a Mac.

### Build on a Mac

```sh
brew install makensis llvm lld
cargo install --locked cargo-xwin
rustup target add x86_64-pc-windows-msvc

git clone https://github.com/SonicKurt/xboxkeys.git
cd xboxkeys
pnpm install
pnpm build:win
```

The installer is then in `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`.

### Build on Windows

Install the [requirements of Tauri](https://tauri.app/start/prerequisites/), Node.js and pnpm. Then:

```sh
pnpm install
pnpm tauri dev      # run it while you change it
pnpm tauri build    # make the installer
```

### Checks

| Command          | What it does                                        |
| ---------------- | --------------------------------------------------- |
| `pnpm typecheck` | Checks the interface                                |
| `pnpm test:rust` | Tests the logic that does not need Windows          |
| `pnpm check:win` | Checks all Rust code for Windows, on a Mac          |
| `pnpm icon`      | Makes every icon size from the drawings             |

### Where things are

| Folder                  | What is in it                                                                   |
| ----------------------- | ------------------------------------------------------------------------------- |
| `src/`                  | The interface                                                                   |
| `src-tauri/src/`        | Window, tray, command line, and the commands for the interface                  |
| `src-tauri/crates/core` | Profiles, the rules for blocking keys and for games, and the step from keys to controller state |
| `src-tauri/crates/win`  | Keyboard and mouse hooks, virtual controllers, running games, and the driver    |
| `src-tauri/driver/`     | The ViGEmBus installer, its checksum and its license                            |

### Commits

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org). The type decides the next version and
what goes into the [changelog](CHANGELOG.md):

| Commit                                          | Version        | In the changelog |
| ----------------------------------------------- | -------------- | ---------------- |
| `fix: …`, `perf: …`, `revert: …`                | 0.3.1 to 0.3.2 | Yes              |
| `feat: …`                                       | 0.3.1 to 0.4.0 | Yes              |
| `feat!: …`, or `BREAKING CHANGE:` in the footer | 0.3.1 to 1.0.0 | Yes              |
| `docs: …`, `refactor: …`, `build: …`, `chore: …` | No new version | No               |

### Make a release

Releases are made on a Mac with [release-it](https://github.com/release-it/release-it).

1. Test the app on Windows, as described below.
2. Make a [GitHub token](https://github.com/settings/personal-access-tokens) that can read and write the **Contents** of
   this repository, and put it in the environment variable `GITHUB_TOKEN`. Without a token, the release page opens in the
   browser, and you add the installer there yourself.
3. Commit everything on `main`, and run `pnpm release`. It runs the checks, raises the version, builds the installer and
   writes the changelog. Then it asks before it commits, tags, pushes and publishes.

`pnpm release --dry-run` shows the steps and changes nothing. If the build fails, run `git restore .` to undo the new
version before you try again.

### Test before a release

The automatic checks do not cover the hooks, the driver or the tray. Test these on a Windows computer:

1. Install the driver in **Settings**. It says **Ready**.
2. Enable four players and click **Start**. `joy.cpl` lists four controllers.
3. Type in Notepad. Mapped keys do nothing there, and other keys work. Turn **Block keys** off, and all keys type.
4. Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F12</kbd>. The controllers disappear.
5. Click **LB** on the **Players** page, and press two mapped keys together. Start, and hold both. The drawing shows only
   LB. Tap each key on its own, and it still works.
6. Turn on **Switch left stick to D-pad**, and set a combination. Start, press it, and push the left stick. The drawing
   shows the D-pad. Press it again, and the drawing shows the stick.
7. Set mouse movement to the right stick, start, and move the mouse. The drawing follows.
8. Close the window. The tray icon stays, and the controllers stay on.
9. Run each command line option, with the app open and with it closed.
10. Turn on **Start with Windows** and **Open in the system tray**, and sign in again.
11. Under **Platforms**, add an emulator from the list, and a custom platform with **Choose file**. Close the window.
    Open each program, and `joy.cpl` lists the controllers. Close it, and they disappear after a few seconds.
12. Turn on **Steam** and open a game. The page shows its name, and the controllers work. Press
    <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F12</kbd>, and they stay off until you open the game again. Do the same with
    an emulator. Close it and open it again as fast as you can, and the controllers are back.
13. Switch that game off in the list and open it. The keyboard works normally.
14. Open a borderless game and an emulator, each with the app in the tray. **Controllers online** shows over them, also
    when the game takes a while to open. Switch the left stick and back, and press
    <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F12</kbd>. Each shows a notification, and the game keeps the focus. Clicks
    go through the notification, and a mapped mouse button stays blocked there. Repeat this on a second monitor and with
    150% scaling.
15. Turn **Show notifications over games** off. Nothing shows.
16. Install the new version over the last one. The profiles and settings are still there.
17. Uninstall the driver in **Settings**. It says **Not installed**. Click **Start**, and a notification shows the reason.

## Credits and licenses

xboxkeys is available under the [MIT license](LICENSE). It also uses the work of others:

- [ViGEmBus](https://github.com/nefarius/ViGEmBus) by Nefarius Software Solutions e.U. makes the virtual controllers.
  Its unchanged installer comes with xboxkeys under the
  [BSD 3-Clause license](src-tauri/driver/ViGEmBus-LICENSE.txt).
- [vigem-client](https://github.com/CasualX/vigem-client) connects the app to the driver, under the MIT license.
- The layout of the players page is inspired by [RPCS3](https://rpcs3.net).

xboxkeys is an independent project. It is not made, supported or approved by Microsoft, Valve, Nefarius
Software Solutions, or the makers of the emulators that it lists. Xbox and Windows are trademarks of Microsoft, and Steam is a trademark
of Valve.
