// The profiles and settings. Changes show at once and are saved in the background, in order.
import { computed, ref, toRaw } from "vue";
import { toast } from "vue-sonner";
import { ipc, type Input, type Library, type Loaded, type Options, type Player, type Preset, type Profile } from "@/lib/ipc";

const library = ref<Library>({
  profiles: [],
  settings: {
    players: [],
    options: { blockKeys: true, startHidden: false, closeToTray: true },
  },
});
const inputNames = ref<Record<Input, string>>({});

let queue: Promise<unknown> = Promise.resolve();
let waiting = 0;

/** Runs `save` after the earlier ones. Rejects with the message to show. */
function enqueue<T>(save: () => Promise<T>, read: (result: T) => Library): Promise<T> {
  waiting++;
  const run = queue.then(save).then(
    (result) => {
      // While newer changes wait, this answer is already out of date.
      if (--waiting === 0) library.value = read(result);
      return result;
    },
    async (error: unknown) => {
      if (--waiting === 0) library.value = (await ipc.load()).library;
      throw error;
    },
  );
  queue = run.catch(() => {});
  return run;
}

function save(action: () => Promise<Library>) {
  enqueue(action, (result) => result).catch((error) => toast.error(String(error)));
}

export function setLoaded(loaded: Loaded) {
  library.value = loaded.library;
  inputNames.value = loaded.inputNames;
}

const profiles = computed(() => library.value.profiles);
const players = computed(() => library.value.settings.players);
const options = computed(() => library.value.settings.options);

function profileOf(index: number): Profile | undefined {
  return profiles.value.find((profile) => profile.id === players.value[index]?.profileId);
}

function playersWith(profileId: string): number[] {
  return players.value.flatMap((player, index) => (player.profileId === profileId ? [index] : []));
}

/** With `keep: false` the change only shows, for a slider that is still moving. */
function editProfile(id: string, edit: (profile: Profile) => void, { keep = true } = {}) {
  const index = profiles.value.findIndex((profile) => profile.id === id);
  if (index < 0) return;
  const changed = structuredClone(toRaw(library.value).profiles[index]);
  edit(changed);
  library.value.profiles[index] = changed;
  if (keep) save(() => ipc.saveProfile(changed));
}

function setPlayer(index: number, change: Partial<Player>) {
  const player = { ...players.value[index], ...change };
  library.value.settings.players[index] = player;
  save(() => ipc.setPlayer(index, player));
}

function setOptions(change: Partial<Options>) {
  const changed = { ...options.value, ...change };
  library.value.settings.options = changed;
  save(() => ipc.setOptions(changed));
}

async function createProfile(name: string, from?: string): Promise<string> {
  const { id } = await enqueue(() => ipc.createProfile(name, from), (result) => result.library);
  return id;
}

const renameProfile = (id: string, name: string) =>
  enqueue(() => ipc.renameProfile(id, name), (result) => result);
const deleteProfile = (id: string) =>
  enqueue(() => ipc.deleteProfile(id), (result) => result);

async function loadPreset(id: string, preset: Preset) {
  try {
    const bindings = await ipc.defaultBindings(preset);
    editProfile(id, (profile) => (profile.bindings = bindings));
  } catch (error) {
    toast.error(String(error));
  }
}

const inputName = (input: Input) => inputNames.value[input] ?? input;

export function useLibrary() {
  return {
    profiles,
    players,
    options,
    profileOf,
    playersWith,
    editProfile,
    setPlayer,
    setOptions,
    createProfile,
    renameProfile,
    deleteProfile,
    loadPreset,
    inputName,
  };
}
