<script setup lang="ts">
import { computed } from "vue";
import { Badge } from "@/components/ui/badge";
import { useEmulation } from "@/composables/useEmulation";
import type { Platform } from "@/lib/ipc";

const props = defineProps<{ platform: Platform; isRunning: boolean; game?: string }>();

const { status } = useEmulation();
const isActive = computed(() => status.value.platform === props.platform);
const text = computed(() => {
  if (!props.isRunning) return "Not running";
  return props.game ? `Running: ${props.game}` : "Running";
});
</script>

<template>
  <div class="flex min-w-0 gap-2" role="status">
    <Badge v-if="isActive">Controllers on</Badge>
    <Badge :variant="isRunning ? 'secondary' : 'outline'" class="max-w-80 shrink">
      <span class="truncate">{{ text }}</span>
    </Badge>
  </div>
</template>
