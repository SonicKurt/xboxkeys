import { ref } from "vue";
import { toast } from "vue-sonner";
import { ipc, type Loaded } from "@/lib/ipc";

const startWithWindows = ref(false);
const program = ref("");

export function setStartup(loaded: Loaded) {
  startWithWindows.value = loaded.startWithWindows;
  program.value = loaded.program;
}

async function setStartWithWindows(enabled: boolean) {
  try {
    startWithWindows.value = await ipc.setStartWithWindows(enabled);
  } catch (error) {
    toast.error(String(error));
  }
}

export function useStartup() {
  return { startWithWindows, program, setStartWithWindows };
}
