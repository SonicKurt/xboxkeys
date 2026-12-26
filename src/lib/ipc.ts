// The commands and events of the Rust side, which are in src-tauri/src/commands.rs.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Control } from "./controls";

/** A key or mouse input, such as `key:30` or `mouse:left`. */
export type Input = string;
export type Bindings = Partial<Record<Control, Input[]>>;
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
}

export interface Library {
  profiles: Profile[];
  settings: { players: Player[]; options: Options };
}

export interface Status {
  running: boolean;
  slots: (number | null)[];
  error: string | null;
}

export interface Loaded {
  library: Library;
  status: Status;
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

export type DriverStep = "downloading" | "installing" | "uninstalling";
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
  setOptions: (options: Options) => invoke<Library>("set_options", { options }),
  setStartWithWindows: (enabled: boolean) =>
    invoke<boolean>("set_start_with_windows", { enabled }),
  start: () => invoke<void>("start"),
  stop: () => invoke<void>("stop"),
  recordInput: () => invoke<Input | null>("record_input"),
  cancelRecording: () => invoke<void>("cancel_recording"),
  driverStatus: () => invoke<DriverStatus>("driver_status"),
  installDriver: () => invoke<DriverOutcome>("install_driver"),
  uninstallDriver: () => invoke<DriverOutcome>("uninstall_driver"),

  onStatus: (handle: (status: Status) => void) =>
    listen<Status>("status", (event) => handle(event.payload)),
  onPreview: (handle: (pads: (PadState | null)[]) => void) =>
    listen<(PadState | null)[]>("preview", (event) => handle(event.payload)),
  onDriverStep: (handle: (step: DriverStep) => void) =>
    listen<DriverStep>("driver-step", (event) => handle(event.payload)),
};
