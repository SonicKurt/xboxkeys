<script setup lang="ts">
import { useId } from "vue";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";

defineProps<{ label: string; hint: string }>();
const model = defineModel<boolean>({ required: true });
const id = useId();
</script>

<template>
  <div class="flex items-center justify-between gap-6">
    <div class="grid gap-1">
      <Label :for="id">{{ label }}</Label>
      <p :id="`${id}-hint`" class="text-muted-foreground text-sm">{{ hint }}</p>
    </div>
    <Switch :id="id" v-model="model" :aria-describedby="`${id}-hint`" />
  </div>
</template>
