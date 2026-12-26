<script setup lang="ts">
import { LoaderCircle, Play, Square } from "@lucide/vue";
import { cn } from "cn";
import { computed } from "vue";
import { RouterLink, useRoute } from "vue-router";
import AppLogo from "@/components/app/AppLogo.vue";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useDriver } from "@/composables/useDriver";
import { useEmulation } from "@/composables/useEmulation";
import { useLibrary } from "@/composables/useLibrary";

const route = useRoute();
const { status, isChanging, toggle } = useEmulation();
const { driver } = useDriver();
const { options, setOptions } = useLibrary();

const links = [
  { name: "player", text: "Players", to: "/players/1" },
  { name: "profiles", text: "Profiles", to: "/profiles" },
  { name: "platforms", text: "Platforms", to: "/platforms" },
  { name: "settings", text: "Settings", to: "/settings" },
];

const driverBadge = computed(() => {
  switch (driver.value?.state) {
    case "ready":
      return { text: "Driver ready", dot: "bg-success" };
    case "notResponding":
      return { text: "Driver not responding", dot: "bg-warning" };
    case "notInstalled":
      return { text: "Driver not installed", dot: "bg-destructive" };
    default:
      return { text: "Checking driver", dot: "bg-muted-foreground" };
  }
});
</script>

<template>
  <header class="bg-card flex h-14 shrink-0 items-center gap-4 border-b px-6">
    <AppLogo class="size-7 shrink-0" />
    <nav class="flex gap-1">
      <RouterLink
        v-for="link in links"
        :key="link.name"
        :to="link.to"
        :aria-current="route.name === link.name ? 'page' : undefined"
        :class="cn(
          'text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 rounded-md px-3 py-1.5 text-sm font-medium outline-none focus-visible:ring-3',
          route.name === link.name && 'bg-accent text-foreground',
        )"
      >
        {{ link.text }}
      </RouterLink>
    </nav>

    <div class="ml-auto flex items-center gap-4">
      <RouterLink
        to="/settings"
        class="text-muted-foreground hover:text-foreground flex items-center gap-2 text-sm whitespace-nowrap"
      >
        <span :class="cn('size-2 rounded-full', driverBadge.dot)" />
        {{ driverBadge.text }}
      </RouterLink>
      <Tooltip>
        <TooltipTrigger as-child>
          <div class="flex items-center gap-2">
            <Switch
              id="block-keys"
              :model-value="options.blockKeys"
              @update:model-value="setOptions({ blockKeys: $event })"
            />
            <Label for="block-keys" class="whitespace-nowrap">Block keys</Label>
          </div>
        </TooltipTrigger>
        <TooltipContent class="max-w-64">
          Mapped keys act only as controller buttons, and other programs do not see them.
        </TooltipContent>
      </Tooltip>
      <Tooltip>
        <TooltipTrigger as-child>
          <Button
            :variant="status.running ? 'destructive' : 'default'"
            :disabled="isChanging"
            class="w-28"
            @click="toggle"
          >
            <LoaderCircle v-if="isChanging" class="animate-spin" />
            <Square v-else-if="status.running" />
            <Play v-else />
            {{ status.running ? "Stop" : "Start" }}
          </Button>
        </TooltipTrigger>
        <TooltipContent>Ctrl+Shift+F12 stops the controllers from anywhere.</TooltipContent>
      </Tooltip>
    </div>
  </header>
</template>
