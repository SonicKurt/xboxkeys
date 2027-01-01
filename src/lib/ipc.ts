// The commands and events of the Rust side, which are in src-tauri/src/commands.rs.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Control } from "./controls";

/** A key or mouse input, such as `key:30` or `mouse:left`. */
export type Input = string;
/** One input, or several that must be held together, such as `key:30+key:31`. */
export type Combo = string;
/** Any one of its combinations presses a control. */
export type Bindings = Partial<Record<Control, Combo[]>>;
export type MouseStick = "none" | "left" | "right";
export type Preset = "wasd" | "numpad";

/** All numbers are percentages. */
export interface Tuning {
  leftStickRange: number;
  rightStickRange: number;
  triggerRange: number;
  limiterRange: number;
  mouseStick: MouseStick;
  mouseSensitivity: number;
  mouseDeadzone: number;
  mouseInvertY: boolean;
  /** Allows the control `stickSwitch`, which lets the left stick keys press the D-pad. */
  stickSwitch: boolean;
}

export interface Profile {
  id: string;
  name: string;
  bindings: Bindings;
  tuning: Tuning;
}

export interface Player {
  enabled: boolean;
  profileId: string;
}

export interface Options {
  blockKeys: boolean;
  startHidden: boolean;
  closeToTray: boolean;
  notifications: boolean;
}

/** `steam`, or the id of a program platform. */
export type Platform = string;

export interface PlatformSettings {
  enabled: boolean;
  players: Player[];
}

/** A platform that is on while one of its programs runs. */
export interface ProgramPlatform extends PlatformSettings {
  id: string;
  name: string;
  /** File names, such as `xemu.exe`. */
  programs: string[];
}

export interface Platforms {
  steam: PlatformSettings;
  /** Steam games that never turn the controllers on. */
  steamExceptions: number[];
  programs: ProgramPlatform[];
}

export interface Library {
  profiles: Profile[];
  settings: { players: Player[]; options: Options; platforms: Platforms };
}

export interface SteamGame {
  id: number;
  name: string;
}

/** What runs now, on the platforms that are turned on. */
export interface Running {
  steam: number | null;
  /** The ids of program platforms. */
  programs: string[];
}

export interface Status {
  running: boolean;
  slots: (number | null)[];
  error: string | null;
  /** What turned the controllers on. Nothing means that a person did. */
  platform: Platform | null;
}

export interface Loaded {
  library: Library;
  status: Status;
  running: Running;
  inputNames: Record<Input, string>;
  startWithWindows: boolean;
  program: string;
}

/** What XInput reports. Up and right are positive. */
export interface PadState {
  buttons: number;
  leftTrigger: number;
  rightTrigger: number;
  leftX: number;
  leftY: number;
  rightX: number;
  rightY: number;
}

export interface DriverStatus {
  state: "notInstalled" | "ready" | "notResponding";
  version: string | null;
}

export type DriverOutcome = "done" | "restartNeeded" | "declined";

export const ipc = {
  load: () => invoke<Loaded>("load"),
  createProfile: (name: string, from?: string) =>
    invoke<{ id: string; library: Library }>("create_profile", { name, from }),
  renameProfile: (id: string, name: string) => invoke<Library>("rename_profile", { id, name }),
  saveProfile: (profile: Profile) => invoke<Library>("save_profile", { profile }),
  deleteProfile: (id: string) => invoke<Library>("delete_profile", { id }),
  defaultBindings: (preset: Preset) => invoke<Bindings>("default_bindings", { preset }),
  setPlayer: (index: number, player: Player) => invoke<Library>("set_player", { index, player }),
  setPlatform: (platform: Platform, settings: PlatformSettings) =>
    invoke<Library>("set_platform", { platform, settings }),
  addPlatform: (name: string, programs: string[]) =>
    invoke<Library>("add_platform", { name, programs }),
  editPlatform: (id: string, name: string, programs: string[]) =>
    invoke<Library>("edit_platform", { id, name, programs }),
  removePlatform: (id: string) => invoke<Library>("remove_platform", { id }),
  setSteamException: (id: number, isException: boolean) =>
    invoke<Library>("set_steam_exception", { id, isException }),
  steamGames: () => invoke<SteamGame[]>("steam_games"),
  setOptions: (options: Options) => invoke<Library>("set_options", { options }),
  setStartWithWindows: (enabled: boolean) =>
    invoke<boolean>("set_start_with_windows", { enabled }),
  start: () => invoke<void>("start"),
  stop: () => invoke<void>("stop"),
  recordInput: () => invoke<Combo | null>("record_input"),
  cancelRecording: () => invoke<void>("cancel_recording"),
  driverStatus: () => invoke<DriverStatus>("driver_status"),
  installDriver: () => invoke<DriverOutcome>("install_driver"),
  uninstallDriver: () => invoke<DriverOutcome>("uninstall_driver"),

  onStatus: (handle: (status: Status) => void) =>
    listen<Status>("status", (event) => handle(event.payload)),
  onRunning: (handle: (running: Running) => void) =>
    listen<Running>("running", (event) => handle(event.payload)),
  onPreview: (handle: (pads: (PadState | null)[]) => void) =>
    listen<(PadState | null)[]>("preview", (event) => handle(event.payload)),
};
