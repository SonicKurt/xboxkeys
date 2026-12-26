<script setup lang="ts">
import { useId } from "vue";
import { Slider } from "@/components/ui/slider";

withDefaults(defineProps<{ label: string; hint?: string; value: number; min?: number; max?: number }>(), {
  min: 5,
  max: 100,
});
/** `keep` is false while the slider still moves. */
const emit = defineEmits<{ change: [value: number, keep: boolean] }>();
const id = useId();

const send = (values: number[] | undefined, keep: boolean) => {
  if (values?.[0] !== undefined) emit("change", values[0], keep);
};
</script>

<template>
  <div class="grid gap-2">
    <div class="flex items-baseline justify-between text-sm">
      <span :id="id" class="font-medium">{{ label }}</span>
      <span class="text-muted-foreground tabular-nums">{{ value }}%</span>
    </div>
    <Slider
      :model-value="[value]"
      :min="min"
      :max="max"
      :step="1"
      :aria-labelledby="id"
      @update:model-value="send($event, false)"
      @value-commit="send($event, true)"
    />
    <p v-if="hint" class="text-muted-foreground text-xs">{{ hint }}</p>
  </div>
</template>
