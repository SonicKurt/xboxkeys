import { ref } from "vue";
import { toast } from "vue-sonner";
import { ipc, type DriverOutcome, type DriverStatus, type DriverStep } from "@/lib/ipc";

const driver = ref<DriverStatus>();
const step = ref<DriverStep | null>(null);
const needsRestart = ref(false);

export async function listenToDriver() {
  await ipc.onDriverStep((changed) => (step.value = changed));
}

async function refresh() {
  try {
    driver.value = await ipc.driverStatus();
  } catch (error) {
    toast.error(String(error));
  }
}

async function run(first: DriverStep, action: () => Promise<DriverOutcome>, done: string) {
  step.value = first;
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

const install = () => run("downloading", ipc.installDriver, "The driver is installed.");
const uninstall = () => run("uninstalling", ipc.uninstallDriver, "The driver is uninstalled.");

export function useDriver() {
  return { driver, step, needsRestart, refresh, install, uninstall };
}
