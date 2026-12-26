<script setup lang="ts">
import { capitalize, computed, ref, watch } from "vue";
import { toast } from "vue-sonner";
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
import { useProfileDialogs } from "@/composables/useProfileDialogs";
import { listNames, playerNames } from "@/lib/players";

const { dialog, close } = useProfileDialogs();
const { profiles, playersWith, platformsWith, createProfile, renameProfile, deleteProfile, setPlayer } = useLibrary();

const name = ref("");
const error = ref("");
const isSaving = ref(false);

watch(dialog, (next) => {
  error.value = "";
  if (next?.kind === "create") name.value = "";
  if (next?.kind === "rename") name.value = next.profile.name;
  if (next?.kind === "duplicate") name.value = `${next.profile.name} copy`;
});

const naming = computed(() => {
  switch (dialog.value?.kind) {
    case "create":
      return { title: "New profile", text: "It starts without any keys.", action: "Create" };
    case "duplicate":
      return {
        title: "Duplicate profile",
        text: `The copy gets all keys and settings of "${dialog.value.profile.name}".`,
        action: "Duplicate",
      };
    case "rename":
      return { title: "Rename profile", text: "Its keys and settings stay the same.", action: "Rename" };
    default:
      return null;
  }
});

const deletion = computed(() => {
  if (dialog.value?.kind !== "delete") return null;
  const { id, name } = dialog.value.profile;
  const users = [
    ...playerNames(playersWith(id)),
    ...platformsWith(id).map((platform) => `the ${platform.name} platform`),
  ];
  // The Rust side picks the first one that is left, too.
  const next = profiles.value.find((profile) => profile.id !== id);
  const text =
    users.length && next
      ? `${capitalize(listNames(users))} will use "${next.name}" instead. You cannot undo this.`
      : "You cannot undo this.";
  return { id, name, text };
});

async function submitName() {
  const current = dialog.value;
  if (!current || current.kind === "delete" || isSaving.value) return;
  isSaving.value = true;
  error.value = "";
  try {
    if (current.kind === "rename") {
      await renameProfile(current.profile.id, name.value);
    } else {
      const from = current.kind === "duplicate" ? current.profile.id : undefined;
      const profileId = await createProfile(name.value, from);
      if (current.player !== undefined) setPlayer(current.player, { profileId });
    }
    close();
  } catch (reason) {
    error.value = String(reason);
  } finally {
    isSaving.value = false;
  }
}

async function confirmDeletion(id: string) {
  close();
  try {
    await deleteProfile(id);
  } catch (reason) {
    toast.error(String(reason));
  }
}
</script>

<template>
  <Dialog :open="naming !== null" @update:open="(open) => open || close()">
    <DialogContent class="sm:max-w-md">
      <form v-if="naming" class="grid gap-5" @submit.prevent="submitName">
        <DialogHeader>
          <DialogTitle>{{ naming.title }}</DialogTitle>
          <DialogDescription>{{ naming.text }}</DialogDescription>
        </DialogHeader>
        <div class="grid gap-2">
          <Label for="profile-name">Name</Label>
          <Input
            id="profile-name"
            v-model="name"
            maxlength="40"
            autocomplete="off"
            :aria-invalid="error !== ''"
            aria-describedby="profile-name-error"
          />
          <p v-if="error" id="profile-name-error" class="text-destructive text-sm">{{ error }}</p>
        </div>
        <DialogFooter>
          <Button type="button" variant="outline" @click="close">Cancel</Button>
          <Button type="submit" :disabled="isSaving || !name.trim()">{{ naming.action }}</Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>

  <AlertDialog :open="deletion !== null" @update:open="(open) => open || close()">
    <AlertDialogContent v-if="deletion">
      <AlertDialogHeader>
        <AlertDialogTitle>Delete "{{ deletion.name }}"?</AlertDialogTitle>
        <AlertDialogDescription>{{ deletion.text }}</AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Cancel</AlertDialogCancel>
        <Button variant="destructive" @click="confirmDeletion(deletion.id)">Delete</Button>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
