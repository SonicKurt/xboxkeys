<script lang="ts">
import type { ProgramPlatform } from "@/lib/ipc";

export type PlatformForm = { kind: "add" } | { kind: "edit"; platform: ProgramPlatform };
</script>

<script setup lang="ts">
import { FolderOpen, Plus, X } from "@lucide/vue";
import { ref, useTemplateRef, watch } from "vue";
import { Badge } from "@/components/ui/badge";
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
import { Label } from "@/components/ui/label";
import { useLibrary } from "@/composables/useLibrary";

const form = defineModel<PlatformForm | null>({ required: true });

const { addPlatform, editPlatform } = useLibrary();
const picker = useTemplateRef("picker");
const name = ref("");
const programs = ref<string[]>([]);
/** What is typed but not in the list yet. */
const typed = ref("");
const error = ref("");
const isSaving = ref(false);

watch(form, (next) => {
  if (!next) return;
  name.value = next.kind === "edit" ? next.platform.name : "";
  programs.value = next.kind === "edit" ? [...next.platform.programs] : [];
  typed.value = "";
  error.value = "";
});

function addProgram(program: string) {
  const added = program.trim();
  if (added && !programs.value.includes(added)) programs.value.push(added);
}

function addTyped() {
  addProgram(typed.value);
  typed.value = "";
}

/** The web view tells only the name of a chosen file, and that is all this needs. */
function addChosen(event: Event) {
  const input = event.target as HTMLInputElement;
  for (const file of input.files ?? []) {
    addProgram(file.name);
    if (!name.value.trim()) name.value = file.name.replace(/\.exe$/i, "").slice(0, 40);
  }
  // Otherwise, choosing the same file again changes nothing.
  input.value = "";
}

async function submit() {
  const current = form.value;
  if (!current || isSaving.value) return;
  addTyped();
  isSaving.value = true;
  error.value = "";
  try {
    if (current.kind === "edit") await editPlatform(current.platform.id, name.value, programs.value);
    else await addPlatform(name.value, programs.value);
    form.value = null;
  } catch (reason) {
    error.value = String(reason);
  } finally {
    isSaving.value = false;
  }
}
</script>

<template>
  <Dialog :open="form !== null" @update:open="(open) => open || (form = null)">
    <DialogContent class="sm:max-w-lg">
      <form v-if="form" class="grid gap-5" @submit.prevent="submit">
        <DialogHeader>
          <DialogTitle>{{ form.kind === "edit" ? "Edit platform" : "Custom platform" }}</DialogTitle>
          <DialogDescription>
            The controllers are on while one of its programs is open. Choose the game or emulator itself. A launcher
            stays open between games, and then so do the controllers.
          </DialogDescription>
        </DialogHeader>
        <div class="grid gap-2">
          <Label for="platform-name">Name</Label>
          <Input id="platform-name" v-model="name" maxlength="40" autocomplete="off" />
        </div>
        <div class="grid gap-2">
          <Label for="platform-program">Programs</Label>
          <div v-if="programs.length" class="flex flex-wrap gap-2">
            <Badge v-for="program in programs" :key="program" variant="secondary" class="max-w-full shrink py-1">
              <span class="truncate">{{ program }}</span>
              <button
                type="button"
                class="focus-visible:ring-ring/50 rounded-sm outline-none focus-visible:ring-3"
                :aria-label="`Remove ${program}`"
                @click="programs = programs.filter((it) => it !== program)"
              >
                <X class="size-3" />
              </button>
            </Badge>
          </div>
          <div class="flex gap-2">
            <Input
              id="platform-program"
              v-model="typed"
              autocomplete="off"
              placeholder="game.exe"
              @keydown.enter.prevent="addTyped"
            />
            <Button type="button" variant="outline" :disabled="!typed.trim()" @click="addTyped"><Plus />Add</Button>
            <Button type="button" variant="outline" @click="picker?.click()"><FolderOpen />Choose file</Button>
            <input ref="picker" type="file" accept=".exe" multiple class="hidden" @change="addChosen" />
          </div>
        </div>
        <p v-if="error" class="text-destructive text-sm" role="alert">{{ error }}</p>
        <DialogFooter>
          <Button type="button" variant="outline" @click="form = null">Cancel</Button>
          <Button type="submit" :disabled="isSaving || !name.trim() || (!programs.length && !typed.trim())">
            {{ form.kind === "edit" ? "Save" : "Add" }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
