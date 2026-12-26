<script setup lang="ts">
import { Check, Plus } from "@lucide/vue";
import { computed, ref, watch } from "vue";
import { toast } from "vue-sonner";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { useLibrary } from "@/composables/useLibrary";
import { type Emulator, emulators } from "@/lib/emulators";

const open = defineModel<boolean>("open", { required: true });
defineEmits<{ custom: [] }>();

const { platforms, addPlatform } = useLibrary();
const search = ref("");
const isSaving = ref(false);

watch(open, () => (search.value = ""));

const found = computed(() => {
  const wanted = String(search.value).trim().toLowerCase();
  return emulators.filter(({ name, system }) => `${name} ${system}`.toLowerCase().includes(wanted));
});

const known = computed(
  () => new Set(platforms.value.programs.flatMap(({ name, programs }) => [name, ...programs].map((it) => it.toLowerCase()))),
);
const isAdded = ({ name, programs }: Emulator) =>
  [name, ...programs].some((it) => known.value.has(it.toLowerCase()));

async function add({ name, programs }: Emulator) {
  isSaving.value = true;
  try {
    await addPlatform(name, programs);
  } catch (error) {
    toast.error(String(error));
  } finally {
    isSaving.value = false;
  }
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent class="sm:max-w-xl">
      <DialogHeader>
        <DialogTitle>Add platforms</DialogTitle>
        <DialogDescription>
          A new platform is on at once, and starts with the players from the Players page.
        </DialogDescription>
      </DialogHeader>
      <Input v-model="search" type="search" placeholder="Search emulators" aria-label="Search emulators" />
      <ul v-if="found.length" class="h-80 divide-y overflow-y-auto rounded-md border">
        <li v-for="emulator in found" :key="emulator.name" class="flex items-center gap-4 px-3 py-2">
          <div class="min-w-0 flex-1">
            <p class="truncate text-sm font-medium">{{ emulator.name }}</p>
            <p class="text-muted-foreground truncate text-sm">
              {{ emulator.system }} · {{ emulator.programs.join(", ") }}
            </p>
          </div>
          <Button
            variant="outline"
            size="sm"
            :disabled="isSaving || isAdded(emulator)"
            :aria-label="isAdded(emulator) ? `${emulator.name} is added` : `Add ${emulator.name}`"
            @click="add(emulator)"
          >
            <template v-if="isAdded(emulator)"><Check />Added</template>
            <template v-else><Plus />Add</template>
          </Button>
        </li>
      </ul>
      <p v-else class="text-muted-foreground flex h-80 items-center justify-center text-sm">
        Not in the list. You can add it as a custom platform.
      </p>
      <DialogFooter class="sm:justify-between">
        <Button variant="outline" @click="$emit('custom')"><Plus />Custom platform</Button>
        <Button @click="open = false">Done</Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
