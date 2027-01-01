<script setup lang="ts">
import { Check, Copy } from "@lucide/vue";
import { useClipboard, useColorMode } from "@vueuse/core";
import { computed } from "vue";
import DriverCard from "@/components/app/DriverCard.vue";
import SettingRow from "@/components/app/SettingRow.vue";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { useLibrary } from "@/composables/useLibrary";
import { useStartup } from "@/composables/useStartup";

const { options, setOptions } = useLibrary();
const { startWithWindows, program, setStartWithWindows } = useStartup();
const { store: theme } = useColorMode();
const { copy, copied, text: copiedText } = useClipboard();

const commands = computed(() =>
  [
    { option: "--tray", text: "Open in the system tray, without a window" },
    { option: "--start", text: "Turn the controllers on, without a window" },
    { option: "--stop", text: "Turn the controllers off, and leave the app open" },
    { option: "--quit", text: "Turn the controllers off and close the app" },
  ].map(({ option, text }) => ({ text, command: `"${program.value}" ${option}` })),
);
</script>

<template>
  <h1 class="text-xl font-semibold">Settings</h1>

  <DriverCard />

  <Card>
    <CardHeader>
      <CardTitle>Startup and system tray</CardTitle>
      <CardDescription>In the tray, the app keeps working without a window.</CardDescription>
    </CardHeader>
    <CardContent class="grid gap-5">
      <SettingRow
        label="Start with Windows"
        hint="Opens xboxkeys when you sign in. The controllers stay off until you or a game on the Platforms page turns them on."
        :model-value="startWithWindows"
        @update:model-value="setStartWithWindows"
      />
      <SettingRow
        label="Open in the system tray"
        hint="Opens without a window. Click the tray icon to show it."
        :model-value="options.startHidden"
        @update:model-value="setOptions({ startHidden: $event })"
      />
      <SettingRow
        label="Keep running when I close the window"
        hint="The app stays in the tray, and the controllers stay on. To close it fully, right-click the tray icon and choose Quit."
        :model-value="options.closeToTray"
        @update:model-value="setOptions({ closeToTray: $event })"
      />
    </CardContent>
  </Card>

  <Card>
    <CardHeader><CardTitle>Keyboard and mouse</CardTitle></CardHeader>
    <CardContent class="grid gap-5">
      <SettingRow
        label="Block mapped keys"
        hint="Mapped keys act only as controller buttons while the controllers are on. All other keys work normally."
        :model-value="options.blockKeys"
        @update:model-value="setOptions({ blockKeys: $event })"
      />
      <p class="text-muted-foreground text-sm">
        Press <kbd class="text-foreground font-sans font-medium">Ctrl+Shift+F12</kbd> to stop the controllers from
        anywhere.
      </p>
    </CardContent>
  </Card>

  <Card>
    <CardHeader><CardTitle>Notifications</CardTitle></CardHeader>
    <CardContent>
      <SettingRow
        label="Show notifications over games"
        hint="Shows for a few seconds when the controllers turn on or off, or when a player switches the left stick. A game in exclusive fullscreen hides them, so set it to borderless."
        :model-value="options.notifications"
        @update:model-value="setOptions({ notifications: $event })"
      />
    </CardContent>
  </Card>

  <Card>
    <CardHeader>
      <CardTitle>Scripts</CardTitle>
      <CardDescription>
        Run these from AutoHotkey, a shortcut or a batch file. They also work when the app is already open.
      </CardDescription>
    </CardHeader>
    <CardContent class="grid gap-3">
      <div v-for="{ text, command } in commands" :key="command" class="flex items-center gap-3">
        <div class="min-w-0 flex-1">
          <p class="text-sm font-medium">{{ text }}</p>
          <code class="text-muted-foreground block truncate text-xs select-text" :title="command">{{ command }}</code>
        </div>
        <Button variant="outline" size="sm" @click="copy(command)">
          <Check v-if="copied && copiedText === command" /><Copy v-else />
          {{ copied && copiedText === command ? "Copied" : "Copy" }}
        </Button>
      </div>
    </CardContent>
  </Card>

  <Card>
    <CardHeader><CardTitle>Appearance</CardTitle></CardHeader>
    <CardContent class="flex items-center justify-between">
      <Label for="theme">Theme</Label>
      <Select v-model="theme">
        <SelectTrigger id="theme" class="w-40"><SelectValue /></SelectTrigger>
        <SelectContent>
          <SelectItem value="auto">Same as Windows</SelectItem>
          <SelectItem value="light">Light</SelectItem>
          <SelectItem value="dark">Dark</SelectItem>
        </SelectContent>
      </Select>
    </CardContent>
  </Card>
</template>
