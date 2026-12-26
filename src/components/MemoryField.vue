<script setup lang="ts">
import { nextTick, ref, watch } from "vue";
import { memoryFromText } from "../logic/mods";

// `save` stores the amount; `mb` then follows, or stays as it was when the save failed.
const props = defineProps<{ id: string; mb: number | null; min?: number; max?: number; save: (mb: number) => Promise<unknown> }>();

// What the slider and the field show while one is being moved; saved on release.
const draft = ref<number | null>(null);
watch(() => props.mb, (mb) => (draft.value = mb), { immediate: true });

async function commit(mb: number | null) {
  if (mb !== null && mb !== props.mb) {
    draft.value = mb;
    await props.save(mb);
    await nextTick();
  }
  draft.value = props.mb;
}

async function typed(event: Event) {
  const input = event.target as HTMLInputElement;
  if (props.min === undefined || props.max === undefined) return;
  await commit(memoryFromText(input.value, props.min, props.max));
  // The draft may not have changed, and then Vue leaves what was typed standing.
  input.value = String(draft.value ?? "");
}
</script>

<template>
  <div class="flex items-center gap-2.5">
    <!-- Keyed on the limits: a range clamps its value to the limits it has, and those come later than the amount. -->
    <input
      :key="`${min}-${max}`"
      type="range" class="w-[220px] accent-(--primary)" aria-label="Memory slider" step="512"
      :min="min" :max="max" :disabled="max === undefined || draft === null"
      v-model.number="draft" @change="commit(draft)"
    />
    <input
      :id="id" type="number" class="input w-[96px]" step="512"
      :min="min" :max="max" :disabled="max === undefined || draft === null"
      :value="draft ?? ''" @change="typed"
    />
    <span class="text-(--muted)">MB</span>
  </div>
</template>
