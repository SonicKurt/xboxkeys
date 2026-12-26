<script setup lang="ts">
import { TriangleAlert } from "@lucide/vue";
import { cn } from "cn";
import { computed, useId } from "vue";
import ProfileSelect from "@/components/profiles/ProfileSelect.vue";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { useLibrary } from "@/composables/useLibrary";
import type { Platform, PlatformSettings } from "@/lib/ipc";
import { playerDots } from "@/lib/players";

const props = defineProps<{ platform: Platform; settings: PlatformSettings }>();

const id = useId();
const { platformName, setPlatformPlayer } = useLibrary();
const hasPlayers = computed(() => props.settings.players.some((player) => player.enabled));
</script>

<template>
  <div class="grid gap-4">
    <div class="grid grid-cols-2 gap-x-8 gap-y-3">
      <div v-for="(player, index) in settings.players" :key="index" class="flex min-w-0 items-center gap-3">
        <Switch
          :id="`${id}-${index}`"
          :model-value="player.enabled"
          @update:model-value="setPlatformPlayer(platform, index, { enabled: $event })"
        />
        <Label :for="`${id}-${index}`" class="whitespace-nowrap">
          <span :class="cn('size-2 rounded-full', player.enabled ? playerDots[index] : 'bg-muted-foreground/40')" />
          Player {{ index + 1 }}
        </Label>
        <ProfileSelect
          class="min-w-0 flex-1"
          :label="`Profile of player ${index + 1} for ${platformName(platform)}`"
          :model-value="player.profileId"
          @update:model-value="setPlatformPlayer(platform, index, { profileId: $event })"
        />
      </div>
    </div>
    <Alert v-if="settings.enabled && !hasPlayers">
      <TriangleAlert />
      <AlertDescription>Turn on at least one player, or the controllers cannot start.</AlertDescription>
    </Alert>
  </div>
</template>
