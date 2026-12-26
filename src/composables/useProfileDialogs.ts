import { ref } from "vue";
import type { Profile } from "@/lib/ipc";

export type ProfileDialog =
  /** With `player`, that player gets the new profile. */
  | { kind: "create"; player?: number }
  | { kind: "duplicate"; profile: Profile; player?: number }
  | { kind: "rename"; profile: Profile }
  | { kind: "delete"; profile: Profile };

const dialog = ref<ProfileDialog | null>(null);

export function useProfileDialogs() {
  return { dialog, open: (next: ProfileDialog) => (dialog.value = next), close: () => (dialog.value = null) };
}
