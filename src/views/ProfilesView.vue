<script setup lang="ts">
import { Copy, Ellipsis, Pencil, Plus, Trash2 } from "@lucide/vue";
import { cn } from "cn";
import { useRouter } from "vue-router";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { useLibrary } from "@/composables/useLibrary";
import { useProfileDialogs } from "@/composables/useProfileDialogs";
import type { Profile } from "@/lib/ipc";
import { playerDots } from "@/lib/players";

const router = useRouter();
const { profiles, players, playersWith, platformsWith, setPlayer } = useLibrary();
const { open } = useProfileDialogs();

function summary({ bindings, tuning }: Profile) {
  const count = Object.keys(bindings).length;
  const keys = count === 0 ? "No keys yet" : `${count} ${count === 1 ? "button" : "buttons"} mapped`;
  return tuning.mouseStick === "none" ? keys : `${keys}, mouse moves the ${tuning.mouseStick} stick`;
}

function use(profileId: string, index: number) {
  setPlayer(index, { profileId });
  void router.push(`/players/${index + 1}`);
}
</script>

<template>
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-xl font-semibold">Profiles</h1>
      <p class="text-muted-foreground text-sm">Any player can use any profile.</p>
    </div>
    <Button @click="open({ kind: 'create' })"><Plus />New profile</Button>
  </div>

  <ul class="bg-card divide-y rounded-xl border">
    <li v-for="profile in profiles" :key="profile.id" class="flex items-center gap-4 px-4 py-3">
      <div class="min-w-0 flex-1">
        <p class="truncate font-medium">{{ profile.name }}</p>
        <p class="text-muted-foreground text-sm">{{ summary(profile) }}</p>
      </div>
      <Badge v-for="index in playersWith(profile.id)" :key="index" variant="outline">
        <span :class="cn('size-2 rounded-full', playerDots[index])" />
        Player {{ index + 1 }}
      </Badge>
      <template v-for="platform in platformsWith(profile.id)" :key="platform.id">
        <Badge v-if="platform.enabled" variant="outline">{{ platform.name }}</Badge>
      </template>
      <DropdownMenu>
        <DropdownMenuTrigger as-child>
          <Button variant="ghost" size="icon" :aria-label="`Actions for ${profile.name}`"><Ellipsis /></Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem v-for="(_, index) in players" :key="index" @select="use(profile.id, index)">
            Use for Player {{ index + 1 }}
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem @select="open({ kind: 'rename', profile })"><Pencil />Rename</DropdownMenuItem>
          <DropdownMenuItem @select="open({ kind: 'duplicate', profile })"><Copy />Duplicate</DropdownMenuItem>
          <DropdownMenuItem
            variant="destructive"
            :disabled="profiles.length === 1"
            @select="open({ kind: 'delete', profile })"
          >
            <Trash2 />Delete
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </li>
  </ul>
</template>
