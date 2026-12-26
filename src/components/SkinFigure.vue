<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { figure } from "../logic/skin";

const props = defineProps<{ src: string; slim: boolean; height: number; swing?: boolean; cape?: string }>();

// A skin of 64 by 32 is laid out differently, and only the picture itself tells.
const old = ref(false);
watch(
  () => props.src,
  (src) => {
    const img = new Image();
    img.onload = () => src === props.src && (old.value = img.naturalHeight === 32);
    img.src = src;
  },
  { immediate: true },
);

const parts = computed(() => figure(props.slim, old.value, props.height / 32, !!props.cape));
</script>

<template>
  <span class="fig" aria-hidden="true" :style="{ '--skin': `url(${JSON.stringify(src)})`, '--cape': cape ? `url(${JSON.stringify(cape)})` : 'none', width: `${height / 2}px`, height: `${height}px` }">
    <b v-for="(part, i) in parts" :key="i" class="fig-part" :class="swing && part.swing" :style="part.style">
      <b v-for="(box, j) in part.boxes" :key="j" class="fig-box" :style="box.style">
        <i v-for="(face, k) in box.faces" :key="k" class="fig-face" :style="face" />
      </b>
    </b>
  </span>
</template>
