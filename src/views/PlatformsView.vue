<script setup lang="ts">
import { Info } from "@lucide/vue";
import { computed } from "vue";
import { RouterLink } from "vue-router";
import SettingRow from "@/components/app/SettingRow.vue";
import PlatformBadges from "@/components/platforms/PlatformBadges.vue";
import PlatformPlayers from "@/components/platforms/PlatformPlayers.vue";
import ProgramPlatforms from "@/components/platforms/ProgramPlatforms.vue";
import SteamGames from "@/components/platforms/SteamGames.vue";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { useGames } from "@/composables/useGames";
import { useLibrary } from "@/composables/useLibrary";
import { useStartup } from "@/composables/useStartup";
import { listNames } from "@/lib/players";

const { options, platforms, setPlatform } = useLibrary();
const { startWithWindows } = useStartup();
const { running, steamGameName } = useGames();

const helpful = computed(() => [
  ...(startWithWindows.value ? [] : ["Start with Windows"]),
  ...(options.value.closeToTray ? [] : ["Keep running when I close the window"]),
]);
</script>

<template>
  <div>
    <h1 class="text-xl font-semibold">Platforms</h1>
    <p class="text-muted-foreground text-sm">
      A game can turn the controllers on when it opens, and off when it closes. If you stop them during the game, they
      stay off until you open it again.
    </p>
  </div>

  <Alert v-if="helpful.length">
    <Info />
    <AlertDescription>
      <p>
        xboxkeys notices games only while it is open, in a window or in the system tray. To keep it open, turn on
        {{ listNames(helpful) }} in
        <RouterLink to="/settings" class="text-foreground underline underline-offset-4">Settings</RouterLink>.
      </p>
    </AlertDescription>
  </Alert>

  <Card>
    <CardHeader>
      <CardTitle>Steam</CardTitle>
      <CardAction v-if="platforms.steam.enabled">
        <PlatformBadges
          platform="steam"
          :is-running="running.steam !== null"
          :game="running.steam === null ? undefined : steamGameName(running.steam)"
        />
      </CardAction>
    </CardHeader>
    <CardContent class="grid gap-5">
      <SettingRow
        label="Turn the controllers on for Steam games"
        hint="These players take part, instead of those on the Players page."
        :model-value="platforms.steam.enabled"
        @update:model-value="setPlatform('steam', { enabled: $event })"
      />
      <PlatformPlayers platform="steam" :settings="platforms.steam" />
      <SteamGames />
    </CardContent>
  </Card>

  <ProgramPlatforms />
</template>
