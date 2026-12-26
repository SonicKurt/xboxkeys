import "@/assets/index.css";
import "vue-sonner/style.css";
import { createApp } from "vue";
import App from "@/App.vue";
import { useDriver } from "@/composables/useDriver";
import { listenToEmulation, setStatus } from "@/composables/useEmulation";
import { setLoaded } from "@/composables/useLibrary";
import { listenToGames, setRunning } from "@/composables/useGames";
import { setStartup } from "@/composables/useStartup";
import { ipc } from "@/lib/ipc";
import { router } from "@/router";

async function start() {
  // Listen first, or a change between the two calls is lost.
  await Promise.all([listenToEmulation(), listenToGames()]);
  const loaded = await ipc.load();
  setLoaded(loaded);
  setStatus(loaded.status);
  setRunning(loaded.running);
  setStartup(loaded);
  void useDriver().refresh();
  createApp(App).use(router).mount("#app");
}

start().catch((error) => {
  document.body.textContent = `xboxkeys could not start: ${error}`;
});
