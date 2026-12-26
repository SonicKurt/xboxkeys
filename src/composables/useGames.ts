// The games that run now, and the Steam games that are installed.
import { ref } from "vue";
import { toast } from "vue-sonner";
import { ipc, type Running, type SteamGame } from "@/lib/ipc";

const running = ref<Running>({ steam: null, programs: [] });
/** Nothing until Steam was asked. */
const steamGames = ref<SteamGame[] | null>(null);

export function setRunning(changed: Running) {
  running.value = changed;
}

export const listenToGames = () => ipc.onRunning(setRunning);

async function refreshSteamGames() {
  try {
    steamGames.value = await ipc.steamGames();
  } catch (error) {
    steamGames.value ??= [];
    toast.error(String(error));
  }
}

/** Steam gives a number to games that someone else added to it, but they are not in its files. */
const steamGameName = (id: number) =>
  steamGames.value?.find((game) => game.id === id)?.name ?? `Steam game ${id}`;

export function useGames() {
  return { running, steamGames, refreshSteamGames, steamGameName };
}
