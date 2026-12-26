<script setup lang="ts">
import type { Control } from "@/lib/controls";
import BindingButton from "./BindingButton.vue";

defineProps<{
  title: string;
  up: Control;
  left: Control;
  right: Control;
  down: Control;
  press?: Control;
}>();
</script>

<template>
  <section class="bg-card rounded-xl border p-3">
    <h3 class="mb-2 text-sm font-semibold">{{ title }}</h3>
    <div class="grid grid-cols-4 gap-1.5">
      <BindingButton :control="up" class="col-span-2 col-start-2" />
      <BindingButton :control="left" class="col-span-2 col-start-1" />
      <BindingButton :control="right" class="col-span-2" />
      <BindingButton :control="down" class="col-span-2 col-start-2" />
      <BindingButton v-if="press" :control="press" class="col-span-4 mt-1" />
    </div>
  </section>
</template>
