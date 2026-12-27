<script setup lang="ts">
import { computed, inject } from "vue";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { useLibrary } from "@/composables/useLibrary";
import type { MouseStick, Tuning } from "@/lib/ipc";
import BindingButton from "./BindingButton.vue";
import { padKey } from "./context";
import PercentSlider from "./PercentSlider.vue";

const { profile } = inject(padKey)!;
const { editProfile } = useLibrary();
const tuning = computed(() => profile.value.tuning);
const usesMouse = computed(() => tuning.value.mouseStick !== "none");

const change = (values: Partial<Tuning>, keep = true) =>
  editProfile(profile.value.id, (profile) => Object.assign(profile.tuning, values), { keep });
</script>

<template>
  <div class="grid grid-cols-2 gap-4">
    <section class="bg-card grid content-start gap-5 rounded-xl border p-4">
      <h3 class="text-sm font-semibold">Sticks and triggers</h3>
      <PercentSlider
        label="Left stick range"
        :value="tuning.leftStickRange"
        @change="(leftStickRange, keep) => change({ leftStickRange }, keep)"
      />
      <PercentSlider
        label="Right stick range"
        :value="tuning.rightStickRange"
        @change="(rightStickRange, keep) => change({ rightStickRange }, keep)"
      />
      <PercentSlider
        label="Trigger range"
        :value="tuning.triggerRange"
        @change="(triggerRange, keep) => change({ triggerRange }, keep)"
      />
      <PercentSlider
        label="Analog limiter"
        hint="How far the keys push a stick while you hold the limiter key, for example to walk."
        :value="tuning.limiterRange"
        @change="(limiterRange, keep) => change({ limiterRange }, keep)"
      />
      <div class="flex items-center justify-between">
        <Label for="stick-switch">Switch left stick to D-pad</Label>
        <Switch
          id="stick-switch"
          :model-value="tuning.stickSwitch"
          @update:model-value="change({ stickSwitch: $event })"
        />
      </div>
      <div v-if="tuning.stickSwitch" class="grid gap-2">
        <BindingButton control="stickSwitch" />
        <p class="text-muted-foreground text-xs">
          Click it, then press two or more buttons together. Use them during a game to turn the left stick into a D-pad,
          and again to turn it back.
        </p>
      </div>
    </section>

    <section class="bg-card grid content-start gap-5 rounded-xl border p-4">
      <h3 class="text-sm font-semibold">Mouse movement</h3>
      <div class="flex items-center justify-between">
        <Label for="mouse-stick">Moves</Label>
        <Select
          :model-value="tuning.mouseStick"
          @update:model-value="change({ mouseStick: $event as MouseStick })"
        >
          <SelectTrigger id="mouse-stick" class="w-40"><SelectValue /></SelectTrigger>
          <SelectContent>
            <SelectItem value="none">Nothing</SelectItem>
            <SelectItem value="left">Left stick</SelectItem>
            <SelectItem value="right">Right stick</SelectItem>
          </SelectContent>
        </Select>
      </div>
      <template v-if="usesMouse">
        <PercentSlider
          label="Sensitivity"
          :min="1"
          :value="tuning.mouseSensitivity"
          @change="(mouseSensitivity, keep) => change({ mouseSensitivity }, keep)"
        />
        <PercentSlider
          label="Deadzone"
          hint="Raise this if small mouse movements do nothing in the game."
          :min="0"
          :max="90"
          :value="tuning.mouseDeadzone"
          @change="(mouseDeadzone, keep) => change({ mouseDeadzone }, keep)"
        />
        <div class="flex items-center justify-between">
          <Label for="mouse-invert">Invert up and down</Label>
          <Switch
            id="mouse-invert"
            :model-value="tuning.mouseInvertY"
            @update:model-value="change({ mouseInvertY: $event })"
          />
        </div>
      </template>
    </section>
  </div>
</template>
