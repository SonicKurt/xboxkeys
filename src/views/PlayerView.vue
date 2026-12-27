<script setup lang="ts">
import { ChevronDown, Copy, Eraser, Gamepad2, Pencil, Plus, Trash2, Users } from "@lucide/vue";
import { cn } from "cn";
import { computed, onBeforeUnmount, provide, watch } from "vue";
import { RouterLink, useRouter } from "vue-router";
import { padKey } from "@/components/pad/context";
import PadLayout from "@/components/pad/PadLayout.vue";
import TuningPanel from "@/components/pad/TuningPanel.vue";
import ProfileSelect from "@/components/profiles/ProfileSelect.vue";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useEmulation } from "@/composables/useEmulation";
import { useLibrary } from "@/composables/useLibrary";
import { useProfileDialogs } from "@/composables/useProfileDialogs";
import { useRecorder } from "@/composables/useRecorder";
import type { Input } from "@/lib/ipc";
import { playerDots, playerList } from "@/lib/players";

const props = defineProps<{ index: number }>();

const router = useRouter();
const { profiles, players, profileOf, platformName, inputsOf, editProfile, setPlayer, loadPreset } = useLibrary();
const { status, pads } = useEmulation();
const { cancel } = useRecorder();
const { open } = useProfileDialogs();

const player = computed(() => players.value[props.index]);
// The Rust side makes sure that every player has a profile.
const profile = computed(() => profileOf(props.index)!);

const others = computed(() =>
  players.value.flatMap(({ enabled }, index) => (enabled && index !== props.index ? [index] : [])),
);
const sameProfile = computed(() =>
  others.value.filter((index) => players.value[index].profileId === player.value.profileId),
);
const usedBy = computed(() => {
  const users = new Map<Input, number[]>();
  for (const index of others.value) {
    // A notice above the keys already tells about these.
    if (sameProfile.value.includes(index)) continue;
    const combos = Object.values(profileOf(index)?.bindings ?? {}).flat();
    for (const input of new Set(combos.flatMap(inputsOf))) {
      users.set(input, [...(users.get(input) ?? []), index]);
    }
  }
  return users;
});

provide(padKey, {
  profile,
  // While a platform has the controllers, this player may have another profile there.
  state: computed(() => (status.value.platform ? null : (pads.value[props.index] ?? null))),
  usedBy,
});

const place = computed(() => {
  if (!status.value.running || status.value.platform || !player.value.enabled) return null;
  const slot = status.value.slots[props.index];
  return slot === null || slot === undefined ? "Connecting" : `Controller ${slot + 1} in games`;
});

watch(() => player.value.profileId, cancel);
watch(() => props.index, cancel);
onBeforeUnmount(cancel);
</script>

<template>
  <Tabs :model-value="String(index + 1)" @update:model-value="router.push(`/players/${$event}`)">
    <TabsList class="w-full">
      <TabsTrigger v-for="(tab, tabIndex) in players" :key="tabIndex" :value="String(tabIndex + 1)">
        <span :class="cn('size-2 rounded-full', tab.enabled ? playerDots[tabIndex] : 'bg-muted-foreground/40')" />
        Player {{ tabIndex + 1 }}
      </TabsTrigger>
    </TabsList>
  </Tabs>

  <div class="flex flex-wrap items-center gap-x-6 gap-y-3">
    <div class="flex items-center gap-2">
      <Switch
        id="enabled"
        :model-value="player.enabled"
        @update:model-value="setPlayer(index, { enabled: $event })"
      />
      <Label for="enabled">Enabled</Label>
    </div>
    <div class="flex items-center gap-2">
      <Label for="profile">Profile</Label>
      <ProfileSelect
        id="profile"
        class="w-52"
        :model-value="player.profileId"
        @update:model-value="setPlayer(index, { profileId: $event })"
      />
      <Button variant="outline" size="sm" @click="open({ kind: 'create', player: index })"><Plus />New</Button>
      <Button variant="outline" size="sm" @click="open({ kind: 'rename', profile })"><Pencil />Rename</Button>
      <Button variant="outline" size="sm" @click="open({ kind: 'duplicate', profile, player: index })">
        <Copy />Duplicate
      </Button>
      <Button variant="outline" size="sm" :disabled="profiles.length === 1" @click="open({ kind: 'delete', profile })">
        <Trash2 />Delete
      </Button>
    </div>
    <Badge v-if="place" variant="secondary" class="ml-auto">{{ place }}</Badge>
  </div>

  <Alert v-if="status.platform">
    <Gamepad2 />
    <AlertDescription>
      <p>
        {{ platformName(status.platform) }} turned the controllers on, with the players from the
        <RouterLink to="/platforms" class="text-foreground underline underline-offset-4">Platforms</RouterLink> page.
      </p>
    </AlertDescription>
  </Alert>

  <Alert v-if="player.enabled && sameProfile.length">
    <Users />
    <AlertDescription>
      {{ playerList(sameProfile) }} also uses this profile, so one key press controls both.
    </AlertDescription>
  </Alert>

  <PadLayout />

  <div class="flex items-center justify-between gap-4">
    <p class="text-muted-foreground text-sm">
      Click a button, then press a key or mouse button, or several together. Esc cancels, Shift+click adds a second
      choice, and right-click clears.
    </p>
    <div class="flex shrink-0 gap-2">
      <DropdownMenu>
        <DropdownMenuTrigger as-child>
          <Button variant="outline" size="sm">Restore defaults<ChevronDown /></Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem @select="loadPreset(profile.id, 'wasd')">WASD keys</DropdownMenuItem>
          <DropdownMenuItem @select="loadPreset(profile.id, 'numpad')">Arrows and numpad</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <Button variant="outline" size="sm" @click="editProfile(profile.id, (it) => (it.bindings = {}))">
        <Eraser />Clear all
      </Button>
    </div>
  </div>

  <TuningPanel />
</template>
