// Waits for the key or mouse button that a control should get.
import { useIntervalFn } from "@vueuse/core";
import { ref } from "vue";
import { toast } from "vue-sonner";
import type { Control } from "@/lib/controls";
import { ipc, type Input } from "@/lib/ipc";

/** The same as in src-tauri/src/commands.rs. */
const seconds = 5;

const recording = ref<Control | null>(null);
const secondsLeft = ref(0);
const countdown = useIntervalFn(() => secondsLeft.value--, 1000, { immediate: false });
let session = 0;

async function record(control: Control, onInput: (input: Input) => void) {
  const own = ++session;
  recording.value = control;
  secondsLeft.value = seconds;
  countdown.pause();
  countdown.resume();
  let input: Input | null = null;
  try {
    input = await ipc.recordInput();
  } catch (error) {
    toast.error(String(error));
  }
  // Another recording took over, or the page is gone.
  if (own !== session) return;
  end();
  if (input) onInput(input);
}

function end() {
  session++;
  recording.value = null;
  countdown.pause();
}

function cancel() {
  if (!recording.value) return;
  end();
  void ipc.cancelRecording();
}

export function useRecorder() {
  return { recording, secondsLeft, record, cancel };
}
