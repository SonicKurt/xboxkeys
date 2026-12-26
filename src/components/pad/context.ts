import type { ComputedRef, InjectionKey } from "vue";
import type { Input, PadState, Profile } from "@/lib/ipc";

export interface PadContext {
  profile: ComputedRef<Profile>;
  /** What the controller does now, or nothing when it is off. */
  state: ComputedRef<PadState | null>;
  /** The other players who take part and use an input too. */
  usedBy: ComputedRef<Map<Input, number[]>>;
}

export const padKey: InjectionKey<PadContext> = Symbol("pad");
