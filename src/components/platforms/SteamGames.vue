<script setup lang="ts">
import { TriangleAlert } from "@lucide/vue";
import { computed, onMounted, ref, useId } from "vue";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { useGames } from "@/composables/useGames";
import { useLibrary } from "@/composables/useLibrary";

const id = useId();
const search = ref("");
const { platforms, setSteamException } = useLibrary();
const { running, steamGames, refreshSteamGames, steamGameName } = useGames();

onMounted(refreshSteamGames);

const exceptions = computed(() => new Set(platforms.value.steamExceptions));

const games = computed(() => {
  const installed = steamGames.value ?? [];
  const known = new Set(installed.map((game) => game.id));
  // Someone may want to change these too, although Steam does not list them as installed.
  const others = new Set([...(running.value.steam ? [running.value.steam] : []), ...exceptions.value]);
  const unlisted = [...others].filter((id) => !known.has(id)).map((id) => ({ id, name: steamGameName(id) }));
  return [...unlisted, ...installed];
});

const found = computed(() => {
  const wanted = String(search.value).trim().toLowerCase();
  return games.value.filter((game) => game.name.toLowerCase().includes(wanted));
});
</script>

<template>
  <div class="grid gap-3">
    <div class="flex items-end justify-between gap-6">
      <div class="grid gap-1">
        <h2 class="text-sm leading-none font-medium">Games</h2>
        <p class="text-muted-foreground text-sm">Games that are off keep the normal keyboard and mouse.</p>
      </div>
      <Input
        v-if="games.length"
        v-model="search"
        type="search"
        class="w-56"
        placeholder="Search games"
        aria-label="Search games"
      />
    </div>
    <Alert>
      <TriangleAlert />
      <AlertDescription>
        Some online games kick or ban players who use virtual controllers. Turn those games off here.
      </AlertDescription>
    </Alert>
    <ul v-if="found.length" class="max-h-80 divide-y overflow-y-auto rounded-md border">
      <li v-for="game in found" :key="game.id" class="flex items-center justify-between gap-4 px-3 py-2">
        <Label :for="`${id}-${game.id}`" class="min-w-0 flex-1 font-normal">
          <span class="truncate">{{ game.name }}</span>
        </Label>
        <Switch
          :id="`${id}-${game.id}`"
          :model-value="!exceptions.has(game.id)"
          @update:model-value="setSteamException(game.id, !$event)"
        />
      </li>
    </ul>
    <p v-else class="text-muted-foreground text-sm">
      <template v-if="!steamGames">Looking for your games</template>
      <template v-else-if="games.length">No game has this name.</template>
      <template v-else>No installed Steam games found.</template>
    </p>
  </div>
</template>
