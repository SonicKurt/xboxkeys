// The profiles and settings. Changes show at once and are saved in the background, in order.
import { computed, ref, toRaw } from "vue";
import { toast } from "vue-sonner";
import {
  ipc,
  type Combo,
  type Input,
  type Library,
  type Loaded,
  type Options,
  type Platform,
  type PlatformSettings,
  type Player,
  type Preset,
  type Profile,
} from "@/lib/ipc";

const library = ref<Library>({
  profiles: [],
  settings: {
    players: [],
    options: { blockKeys: true, startHidden: false, closeToTray: true, notifications: true },
    platforms: {
      steam: { enabled: false, players: [] },
      steamExceptions: [],
      programs: [],
    },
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
const platforms = computed(() => library.value.settings.platforms);

function profileOf(index: number): Profile | undefined {
  return profiles.value.find((profile) => profile.id === players.value[index]?.profileId);
}

function playersWith(profileId: string): number[] {
  return players.value.flatMap((player, index) => (player.profileId === profileId ? [index] : []));
}

/** The platforms where a player who takes part has the profile. */
function platformsWith(profileId: string) {
  const all = [{ id: "steam", name: platformName("steam"), ...platforms.value.steam }, ...platforms.value.programs];
  return all.filter(({ players }) =>
    players.some((player) => player.enabled && player.profileId === profileId),
  );
}

function platformSettings(platform: Platform): PlatformSettings | undefined {
  if (platform === "steam") return platforms.value.steam;
  return platforms.value.programs.find(({ id }) => id === platform);
}

function platformName(platform: Platform): string {
  if (platform === "steam") return "Steam";
  return platforms.value.programs.find(({ id }) => id === platform)?.name ?? "";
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

function setPlatform(platform: Platform, change: Partial<PlatformSettings>) {
  const current = platformSettings(platform);
  if (!current) return;
  Object.assign(current, change);
  const settings = { enabled: current.enabled, players: current.players };
  save(() => ipc.setPlatform(platform, settings));
}

function setPlatformPlayer(platform: Platform, index: number, change: Partial<Player>) {
  const players = platformSettings(platform)?.players;
  if (!players) return;
  setPlatform(platform, {
    players: players.map((player, at) => (at === index ? { ...player, ...change } : player)),
  });
}

const addPlatform = (name: string, programs: string[]) =>
  enqueue(() => ipc.addPlatform(name, programs), (result) => result);
const editPlatform = (id: string, name: string, programs: string[]) =>
  enqueue(() => ipc.editPlatform(id, name, programs), (result) => result);
const removePlatform = (id: string) =>
  enqueue(() => ipc.removePlatform(id), (result) => result);

function setSteamException(id: number, isException: boolean) {
  const others = platforms.value.steamExceptions.filter((exception) => exception !== id);
  library.value.settings.platforms.steamExceptions = isException ? [...others, id] : others;
  save(() => ipc.setSteamException(id, isException));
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
const inputsOf = (combo: Combo): Input[] => combo.split("+");
const comboName = (combo: Combo) => inputsOf(combo).map(inputName).join(" + ");

export function useLibrary() {
  return {
    profiles,
    players,
    options,
    platforms,
    profileOf,
    playersWith,
    platformsWith,
    platformName,
    editProfile,
    setPlayer,
    setPlatform,
    setPlatformPlayer,
    addPlatform,
    editPlatform,
    removePlatform,
    setSteamException,
    setOptions,
    createProfile,
    renameProfile,
    deleteProfile,
    loadPreset,
    inputName,
    inputsOf,
    comboName,
  };
}
