import { ref } from "vue";
import { toast } from "vue-sonner";
import { ipc, type DriverOutcome, type DriverStatus } from "@/lib/ipc";

const driver = ref<DriverStatus>();
const step = ref<"installing" | "uninstalling" | null>(null);
const needsRestart = ref(false);

async function refresh() {
  try {
    driver.value = await ipc.driverStatus();
  } catch (error) {
    toast.error(String(error));
  }
}

async function run(current: "installing" | "uninstalling", action: () => Promise<DriverOutcome>, done: string) {
  step.value = current;
  try {
    const outcome = await action();
    if (outcome === "done") toast.success(done);
    if (outcome === "restartNeeded") needsRestart.value = true;
    if (outcome === "declined") toast.info("Nothing changed. Windows needs your permission for this.");
  } catch (error) {
    toast.error(String(error), { duration: 10_000 });
  } finally {
    await refresh();
    step.value = null;
  }
}

const install = () => run("installing", ipc.installDriver, "The driver is installed.");
const uninstall = () => run("uninstalling", ipc.uninstallDriver, "The driver is uninstalled.");

export function useDriver() {
  return { driver, step, needsRestart, refresh, install, uninstall };
}
