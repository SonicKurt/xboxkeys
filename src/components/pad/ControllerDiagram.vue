<script setup lang="ts">
import { cn } from "cn";
import { computed, inject } from "vue";
import { isActive, type Control } from "@/lib/controls";
import { padKey } from "./context";

const { state } = inject(padKey)!;

/** How far the drawn sticks move. */
const reach = 12;
const stick = (x = 0, y = 0) => ({ x: (x / 32767) * reach, y: (-y / 32767) * reach });
const leftStick = computed(() => stick(state.value?.leftX, state.value?.leftY));
const rightStick = computed(() => stick(state.value?.rightX, state.value?.rightY));

const part = (control: Control) =>
  cn("stroke-border fill-muted transition-colors duration-75", isActive(control, state.value) && "fill-primary stroke-primary");
const letter = (control: Control) =>
  cn("fill-muted-foreground text-[13px] font-semibold", isActive(control, state.value) && "fill-primary-foreground");

const face = [
  { control: "y", x: 312, y: 92 },
  { control: "x", x: 284, y: 120 },
  { control: "b", x: 340, y: 120 },
  { control: "a", x: 312, y: 148 },
] as const;
</script>

<template>
  <svg viewBox="0 0 420 290" class="w-full" role="img" aria-label="What the controller does now" stroke-width="2">
    <path :class="part('leftTrigger')" d="M84 40C86 18 98 8 114 8C128 8 134 16 134 28V40Z" />
    <path :class="part('rightTrigger')" d="M336 40C334 18 322 8 306 8C292 8 286 16 286 28V40Z" />
    <path :class="part('leftBumper')" d="M70 66C76 50 90 46 108 46H150V62C120 62 96 64 70 66Z" />
    <path :class="part('rightBumper')" d="M350 66C344 50 330 46 312 46H270V62C300 62 324 64 350 66Z" />
    <path
      class="stroke-border fill-card"
      d="M126 60H294C344 60 366 84 378 126L400 208C412 254 392 280 362 280C338 280 322 266 306 244L292 224C284 214 276 210 262 210H158C144 210 136 214 128 224L114 244C98 266 82 280 58 280C28 280 8 254 20 208L42 126C54 84 76 60 126 60Z"
    />

    <circle class="stroke-border fill-background" cx="108" cy="120" r="32" />
    <circle :class="part('leftThumb')" :cx="108 + leftStick.x" :cy="120 + leftStick.y" r="20" />
    <circle class="stroke-border fill-background" cx="260" cy="178" r="28" />
    <circle :class="part('rightThumb')" :cx="260 + rightStick.x" :cy="178 + rightStick.y" r="18" />

    <rect :class="part('dpadUp')" x="151" y="150" width="18" height="20" rx="3" />
    <rect :class="part('dpadDown')" x="151" y="188" width="18" height="20" rx="3" />
    <rect :class="part('dpadLeft')" x="131" y="170" width="20" height="18" rx="3" />
    <rect :class="part('dpadRight')" x="169" y="170" width="20" height="18" rx="3" />

    <circle :class="part('guide')" cx="210" cy="92" r="13" />
    <rect :class="part('back')" x="172" y="120" width="22" height="12" rx="6" />
    <rect :class="part('start')" x="226" y="120" width="22" height="12" rx="6" />

    <g v-for="{ control, x, y } in face" :key="control">
      <circle :class="part(control)" :cx="x" :cy="y" r="15" />
      <text :class="letter(control)" :x="x" :y="y" stroke="none" text-anchor="middle" dominant-baseline="central">
        {{ control.toUpperCase() }}
      </text>
    </g>
  </svg>
</template>
