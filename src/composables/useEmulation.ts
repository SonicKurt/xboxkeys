import { ref, shallowRef } from "vue";
import { toast } from "vue-sonner";
import { ipc, type PadState, type Status } from "@/lib/ipc";

const status = ref<Status>({ running: false, slots: [], error: null, platform: null });
const pads = shallowRef<(PadState | null)[]>([]);
const isChanging = ref(false);

export function setStatus(changed: Status) {
  status.value = changed;
  if (!changed.running) pads.value = [];
}

export async function listenToEmulation() {
  await Promise.all([ipc.onStatus(setStatus), ipc.onPreview((changed) => (pads.value = changed))]);
}

async function toggle() {
  isChanging.value = true;
  try {
    await (status.value.running ? ipc.stop() : ipc.start());
  } catch (error) {
    toast.error(String(error));
  } finally {
    isChanging.value = false;
  }
}

export function useEmulation() {
  return { status, pads, isChanging, toggle };
}
