<script setup lang="ts">
import { ChevronRight, Ellipsis, Pencil, Plus, Trash2 } from "@lucide/vue";
import { cn } from "cn";
import { ref } from "vue";
import { toast } from "vue-sonner";
import AddPlatformDialog from "@/components/platforms/AddPlatformDialog.vue";
import PlatformBadges from "@/components/platforms/PlatformBadges.vue";
import PlatformFormDialog, { type PlatformForm } from "@/components/platforms/PlatformFormDialog.vue";
import PlatformPlayers from "@/components/platforms/PlatformPlayers.vue";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Switch } from "@/components/ui/switch";
import { useGames } from "@/composables/useGames";
import { useLibrary } from "@/composables/useLibrary";
import type { ProgramPlatform } from "@/lib/ipc";
import { playerList } from "@/lib/players";

const { platforms, setPlatform, removePlatform } = useLibrary();
const { running } = useGames();

const isAdding = ref(false);
const form = ref<PlatformForm | null>(null);
const removed = ref<ProgramPlatform | null>(null);
/** The platform whose players show. */
const opened = ref<string | null>(null);

function summary({ programs, players }: ProgramPlatform) {
  const active = players.flatMap((player, index) => (player.enabled ? [index] : []));
  return `${programs.join(", ")} · ${active.length ? playerList(active) : "No players"}`;
}

function addCustom() {
  isAdding.value = false;
  form.value = { kind: "add" };
}

async function remove(id: string) {
  removed.value = null;
  try {
    await removePlatform(id);
  } catch (error) {
    toast.error(String(error));
  }
}
</script>

<template>
  <Card>
    <CardHeader>
      <CardTitle>Emulators and other programs</CardTitle>
      <CardDescription>The controllers are on while the program is open.</CardDescription>
      <CardAction>
        <Button size="sm" @click="isAdding = true"><Plus />Add platform</Button>
      </CardAction>
    </CardHeader>
    <CardContent>
      <ul v-if="platforms.programs.length" class="divide-y rounded-md border">
        <li v-for="platform in platforms.programs" :key="platform.id">
          <div class="flex items-center gap-3 px-3 py-2.5">
            <button
              type="button"
              class="focus-visible:ring-ring/50 flex min-w-0 flex-1 items-center gap-3 rounded-sm text-left outline-none focus-visible:ring-3"
              :aria-expanded="opened === platform.id"
              @click="opened = opened === platform.id ? null : platform.id"
            >
              <ChevronRight
                :class="cn(
                  'text-muted-foreground size-4 shrink-0 transition-transform',
                  opened === platform.id && 'rotate-90',
                )"
              />
              <span class="grid min-w-0">
                <span class="truncate text-sm font-medium">{{ platform.name }}</span>
                <span class="text-muted-foreground truncate text-sm">{{ summary(platform) }}</span>
              </span>
            </button>
            <PlatformBadges
              v-if="platform.enabled"
              class="shrink-0"
              :platform="platform.id"
              :is-running="running.programs.includes(platform.id)"
            />
            <Switch
              :aria-label="`Turn the controllers on for ${platform.name}`"
              :model-value="platform.enabled"
              @update:model-value="setPlatform(platform.id, { enabled: $event })"
            />
            <DropdownMenu>
              <DropdownMenuTrigger as-child>
                <Button variant="ghost" size="icon" :aria-label="`Actions for ${platform.name}`"><Ellipsis /></Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                <DropdownMenuItem @select="form = { kind: 'edit', platform }"><Pencil />Edit</DropdownMenuItem>
                <DropdownMenuItem variant="destructive" @select="removed = platform"><Trash2 />Remove</DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
          <PlatformPlayers
            v-if="opened === platform.id"
            class="border-t px-4 py-4"
            :platform="platform.id"
            :settings="platform"
          />
        </li>
      </ul>
      <p v-else class="text-muted-foreground text-sm">No platforms yet. Add an emulator or any other program.</p>
    </CardContent>
  </Card>

  <AddPlatformDialog v-model:open="isAdding" @custom="addCustom" />
  <PlatformFormDialog v-model="form" />

  <AlertDialog :open="removed !== null" @update:open="(open) => open || (removed = null)">
    <AlertDialogContent v-if="removed">
      <AlertDialogHeader>
        <AlertDialogTitle>Remove "{{ removed.name }}"?</AlertDialogTitle>
        <AlertDialogDescription>
          The program no longer turns the controllers on. Your profiles stay, and you can add the platform again.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Cancel</AlertDialogCancel>
        <Button variant="destructive" @click="remove(removed.id)">Remove</Button>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
