<script setup lang="ts">
import BindingButton from "./BindingButton.vue";
import ControllerDiagram from "./ControllerDiagram.vue";
import DirectionGroup from "./DirectionGroup.vue";
</script>

<template>
  <div class="grid grid-cols-[minmax(0,15rem)_minmax(0,1fr)_minmax(0,15rem)] gap-4">
    <div class="flex flex-col gap-4">
      <DirectionGroup title="D-pad" up="dpadUp" left="dpadLeft" right="dpadRight" down="dpadDown" />
      <DirectionGroup
        title="Left stick"
        up="leftStickUp"
        left="leftStickLeft"
        right="leftStickRight"
        down="leftStickDown"
        press="leftThumb"
      />
    </div>

    <section class="bg-card flex flex-col gap-4 rounded-xl border p-4">
      <div class="grid grid-cols-4 gap-1.5">
        <BindingButton control="leftTrigger" />
        <BindingButton control="leftBumper" />
        <BindingButton control="rightBumper" />
        <BindingButton control="rightTrigger" />
      </div>
      <div class="flex flex-1 items-center justify-center">
        <ControllerDiagram class="max-w-md" />
      </div>
      <div class="grid grid-cols-3 gap-1.5">
        <BindingButton control="back" />
        <BindingButton control="guide" />
        <BindingButton control="start" />
        <BindingButton control="limiter" class="col-start-2" />
      </div>
    </section>

    <div class="flex flex-col gap-4">
      <DirectionGroup title="Face buttons" up="y" left="x" right="b" down="a" />
      <DirectionGroup
        title="Right stick"
        up="rightStickUp"
        left="rightStickLeft"
        right="rightStickRight"
        down="rightStickDown"
        press="rightThumb"
      />
    </div>
  </div>
</template>
