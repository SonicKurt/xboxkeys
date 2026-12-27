<script setup lang="ts">
import { TriangleAlert } from "@lucide/vue";
import { cn } from "cn";
import { computed, inject } from "vue";
import { toast } from "vue-sonner";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useLibrary } from "@/composables/useLibrary";
import { useRecorder } from "@/composables/useRecorder";
import { controlNames, isActive, type Control } from "@/lib/controls";
import { playerList } from "@/lib/players";
import { padKey } from "./context";

const props = defineProps<{ control: Control }>();

const { profile, state, usedBy } = inject(padKey)!;
const { editProfile, inputName, inputsOf, comboName } = useLibrary();
const { recording, secondsLeft, record } = useRecorder();

const combos = computed(() => profile.value.bindings[props.control] ?? []);
const isRecording = computed(() => recording.value === props.control);
const active = computed(() => isActive(props.control, state.value));
const text = computed(() => combos.value.map(comboName).join(" or ") || "Not set");
const conflicts = computed(() =>
  [...new Set(combos.value.flatMap(inputsOf))].flatMap((input) => {
    const players = usedBy.value.get(input);
    return players ? [`${playerList(players)} also uses ${inputName(input)}.`] : [];
  }),
);

function start(event: MouseEvent) {
  const { id } = profile.value;
  const add = event.shiftKey;
  void record(props.control, (combo) => {
    // A single key would switch the stick by accident.
    if (props.control === "stickSwitch" && inputsOf(combo).length < 2) {
      toast.error("Press two or more buttons together.");
      return;
    }
    editProfile(id, ({ bindings }) => {
      const others = add ? (bindings[props.control] ?? []).filter((other) => other !== combo) : [];
      bindings[props.control] = [...others, combo];
    });
  });
}

function clear() {
  if (combos.value.length === 0) return;
  editProfile(profile.value.id, ({ bindings }) => delete bindings[props.control]);
}
</script>

<template>
  <div class="relative min-w-0">
    <button
      type="button"
      :class="cn(
        'bg-background hover:border-primary/60 focus-visible:border-ring focus-visible:ring-ring/50 flex w-full min-w-0 flex-col items-center gap-0.5 rounded-md border px-2 py-1.5 outline-none focus-visible:ring-3',
        active && 'border-primary bg-primary/15',
        isRecording && 'border-primary ring-primary/30 ring-3',
      )"
      @click="start"
      @contextmenu.prevent="clear"
    >
      <span class="text-muted-foreground text-xs leading-4">{{ controlNames[control] }}</span>
      <span
        :class="cn(
          'w-full truncate text-center text-sm leading-5 font-medium',
          combos.length === 0 && !isRecording && 'text-muted-foreground font-normal',
          isRecording && 'text-primary tabular-nums',
        )"
        :title="isRecording ? undefined : text"
      >
        {{ isRecording ? `Press… ${secondsLeft}` : text }}
      </span>
    </button>
    <Tooltip v-if="conflicts.length">
      <TooltipTrigger as-child>
        <span class="text-warning absolute top-1 right-1" role="img" aria-label="Shared key">
          <TriangleAlert class="size-3.5" />
        </span>
      </TooltipTrigger>
      <TooltipContent class="max-w-64">
        <p v-for="conflict in conflicts" :key="conflict">{{ conflict }}</p>
        <p>One press works for both.</p>
      </TooltipContent>
    </Tooltip>
  </div>
</template>
