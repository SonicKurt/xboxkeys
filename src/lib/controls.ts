import type { PadState } from "./ipc";

const names = {
  a: "A",
  b: "B",
  x: "X",
  y: "Y",
  dpadUp: "Up",
  dpadDown: "Down",
  dpadLeft: "Left",
  dpadRight: "Right",
  leftBumper: "LB",
  rightBumper: "RB",
  leftTrigger: "LT",
  rightTrigger: "RT",
  leftThumb: "Press (LS)",
  rightThumb: "Press (RS)",
  back: "Back",
  start: "Start",
  guide: "Guide",
  leftStickUp: "Up",
  leftStickDown: "Down",
  leftStickLeft: "Left",
  leftStickRight: "Right",
  rightStickUp: "Up",
  rightStickDown: "Down",
  rightStickLeft: "Left",
  rightStickRight: "Right",
  limiter: "Analog limiter",
  stickSwitch: "Combination",
} as const;

export type Control = keyof typeof names;
export const controlNames: Record<Control, string> = names;

/** The buttons of XInput, one bit each. */
const buttons: Partial<Record<Control, number>> = {
  dpadUp: 0x0001,
  dpadDown: 0x0002,
  dpadLeft: 0x0004,
  dpadRight: 0x0008,
  start: 0x0010,
  back: 0x0020,
  leftThumb: 0x0040,
  rightThumb: 0x0080,
  leftBumper: 0x0100,
  rightBumper: 0x0200,
  guide: 0x0400,
  a: 0x1000,
  b: 0x2000,
  x: 0x4000,
  y: 0x8000,
};

/** Less than this is not shown as a push of the stick. */
const pushed = 4000;

export function isActive(control: Control, pad: PadState | null | undefined): boolean {
  if (!pad) return false;
  const bit = buttons[control];
  if (bit !== undefined) return (pad.buttons & bit) !== 0;
  switch (control) {
    case "leftTrigger":
      return pad.leftTrigger > 0;
    case "rightTrigger":
      return pad.rightTrigger > 0;
    case "leftStickUp":
      return pad.leftY > pushed;
    case "leftStickDown":
      return pad.leftY < -pushed;
    case "leftStickLeft":
      return pad.leftX < -pushed;
    case "leftStickRight":
      return pad.leftX > pushed;
    case "rightStickUp":
      return pad.rightY > pushed;
    case "rightStickDown":
      return pad.rightY < -pushed;
    case "rightStickLeft":
      return pad.rightX < -pushed;
    case "rightStickRight":
      return pad.rightX > pushed;
    default:
      return false;
  }
}
