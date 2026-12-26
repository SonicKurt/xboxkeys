<script setup lang="ts">
import { computed, type HTMLAttributes } from "vue";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { useLibrary } from "@/composables/useLibrary";

const props = defineProps<{ id?: string; label?: string; class?: HTMLAttributes["class"] }>();
/** The id of the profile. */
const model = defineModel<string>({ required: true });

const { profiles } = useLibrary();
const name = computed(() => profiles.value.find((profile) => profile.id === model.value)?.name);
</script>

<template>
  <Select v-model="model">
    <!-- The name is given here, because the list does not notice a rename. -->
    <SelectTrigger :id="id" :aria-label="label" :class="props.class">
      <SelectValue><span class="truncate">{{ name }}</span></SelectValue>
    </SelectTrigger>
    <SelectContent>
      <SelectItem v-for="profile in profiles" :key="profile.id" :value="profile.id">{{ profile.name }}</SelectItem>
    </SelectContent>
  </Select>
</template>
