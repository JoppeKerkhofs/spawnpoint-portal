<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from "vue";
import {
  accountSetCape, accountSkin, openSkinsFolder, skinsAdd, skinsKeepCurrent, skinsList, skinsRemove, skinsUpdate, skinsWear,
  type CommandError, type SavedSkin, type Skin,
} from "../api";
import AppButton from "../components/AppButton.vue";
import ConfirmDialog from "../components/ConfirmDialog.vue";
import EmptyState from "../components/EmptyState.vue";
import Note from "../components/Note.vue";
import Skeleton from "../components/Skeleton.vue";
import SkinFigure from "../components/SkinFigure.vue";
import Spinner from "../components/Spinner.vue";
import StatePill from "../components/StatePill.vue";
import ViewHead from "../components/ViewHead.vue";
import { errorText } from "../logic/format";
import { playerName, view } from "../logic/operation";
import { facing, tiles as tilesOf } from "../logic/skin";

const folder = ref("");
const skins = ref<SavedSkin[]>([]);
const current = ref<Skin | null>(null);
const loaded = ref(false);
const busy = ref(false);
const error = ref<CommandError | null>(null);
const done = ref("");

const selected = ref<string | null>(null);
const tiles = computed(() => tilesOf(skins.value, current.value));
const sel = computed(() => tiles.value.find((t) => t.file === selected.value) ?? tiles.value[0] ?? null);

async function loadSkins() {
  const got = await skinsList();
  folder.value = got.folder;
  skins.value = got.skins;
}

// Every button goes through here: one at a time, the list read again after it, its error shown.
async function run(action: () => Promise<string | void>) {
  busy.value = true;
  error.value = null;
  done.value = "";
  try {
    done.value = (await action()) ?? "";
    await loadSkins();
  } catch (e) {
    error.value = e as CommandError;
  } finally {
    busy.value = false;
  }
}

onMounted(async () => {
  await run(async () => {});
  loaded.value = true;
});
// The skin at Mojang needs a sign-in and the network; the saved skins show without either.
const asking = ref(false);
watch(playerName, async (name) => {
  current.value = null;
  if (!name) return;
  asking.value = true;
  try {
    current.value = await accountSkin();
  } catch (e) {
    error.value = e as CommandError;
  } finally {
    asking.value = false;
  }
}, { immediate: true });

const add = () => run(async () => {
  const added = await skinsAdd();
  if (!added) return;
  selected.value = added.file;
  return `Added ${added.file}. Rename it or switch its arms if they look wrong.`;
});

const renaming = ref(false);
const draft = ref("");
const nameInput = ref<HTMLInputElement | null>(null);
watch(sel, (now, before) => now?.file !== before?.file && (renaming.value = false));

async function startRename(name: string) {
  draft.value = name;
  renaming.value = true;
  await nextTick();
  nameInput.value?.select();
}

async function keep() {
  let name = "";
  await run(async () => {
    const kept = await skinsKeepCurrent();
    selected.value = kept.file;
    name = kept.name;
    return `Kept your current skin as ${kept.file}. Give it a name.`;
  });
  // After the kept skin's tile is the selected one, which closes a rename that was open.
  await nextTick();
  if (name) await startRename(name);
}

const wear = (file: string, name: string) => run(async () => {
  current.value = await skinsWear(file);
  return `${playerName.value} now wears ${name}. A game that is running shows it after a restart.`;
});

const saveName = (file: string, slim: boolean) => run(async () => {
  await skinsUpdate(file, draft.value, slim);
  renaming.value = false;
});

// The arms of the skin that is worn are changed at Mojang too, so what shows here is what others see.
const setArms = (file: string, name: string, slim: boolean, wearing: boolean) => run(async () => {
  await skinsUpdate(file, name, slim);
  if (wearing) current.value = await skinsWear(file);
});

// The cape belongs to the account, not to a skin, so every figure wears the one that is on.
const cape = computed(() => current.value?.capes.find((c) => c.active));
// Picking a cape only shows it on the large figure; `undefined` follows the one that is worn.
const pickedCape = ref<string | null>();
const shownCape = computed(() => (pickedCape.value === undefined ? cape.value : current.value?.capes.find((c) => c.id === pickedCape.value)));
const capeDiffers = computed(() => shownCape.value?.id !== cape.value?.id);
const wearCape = () => run(async () => {
  const picked = shownCape.value;
  current.value = await accountSetCape(picked?.id ?? null);
  pickedCape.value = undefined;
  return picked ? `${playerName.value} now wears the ${picked.name} cape.` : `${playerName.value} wears no cape now.`;
});

const askRemove = ref(false);
const remove = (file: string, name: string) => {
  askRemove.value = false;
  return run(async () => {
    await skinsRemove(file);
    return `Removed ${name}.`;
  });
};

const openFolder = () => run(openSkinsFolder);

const turned = ref(28);
const turn = computed(() => facing(turned.value));
let drag: { x: number; from: number } | null = null;

function down(e: PointerEvent) {
  drag = { x: e.clientX, from: turned.value };
  (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
}
function move(e: PointerEvent) {
  if (drag) turned.value = drag.from + (e.clientX - drag.x) * 0.8;
}
function key(e: KeyboardEvent) {
  const to = e.key === "ArrowLeft" ? turned.value - 15 : e.key === "ArrowRight" ? turned.value + 15 : e.key === "Home" ? 0 : null;
  if (to === null) return;
  e.preventDefault();
  turned.value = to;
}
</script>

<template>
  <ViewHead title="Skins" :summary="folder ? `Saved in ${folder} as PNG files, with their names and arm kinds in an index.` : ''">
    <template #actions>
      <AppButton variant="secondary" icon="folder" @click="openFolder">Open folder</AppButton>
      <AppButton variant="primary" icon="upload" :disabled="busy" @click="add">Add a skin file</AppButton>
    </template>
  </ViewHead>
  <div class="content">
    <Note v-if="!playerName" kind="warn">
      Wearing a skin needs a sign-in.
      <AppButton variant="secondary" size="small" class="ml-2" @click="view = 'account'">Go to Account</AppButton>
    </Note>
    <Note v-if="error" kind="err" role="alert">{{ errorText(error) }}</Note>
    <Note v-if="done" kind="info" icon="check" role="status">{{ done }}</Note>

    <EmptyState v-if="loaded && !sel" title="No skins yet">
      Your skins folder is empty. Add a PNG skin file. Skins must be 64 × 64 pixels.
      <template #action><AppButton variant="primary" icon="upload" :disabled="busy" @click="add">Add a skin file</AppButton></template>
    </EmptyState>

    <div v-if="sel" class="flex flex-wrap items-start gap-4">
      <section class="card w-[330px] flex-none" aria-labelledby="skin-selected">
        <div
          class="fig-stage"
          tabindex="0"
          role="slider"
          aria-label="Turn the figure"
          aria-valuemin="0"
          aria-valuemax="359"
          :aria-valuenow="turn.angle"
          :aria-valuetext="turn.text"
          @pointerdown="down"
          @pointermove="move"
          @pointerup="drag = null"
          @pointercancel="drag = null"
          @keydown="key"
        >
          <div class="fig-floor" aria-hidden="true" />
          <SkinFigure :src="sel.picture" :slim="sel.slim" :cape="shownCape?.url" :height="288" swing :style="{ transform: `rotateX(-12deg) rotateY(${turned}deg)` }" />
          <span class="fig-hint">Drag or use ← → to turn</span>
        </div>
        <div class="card-body flex flex-col gap-2.5">
          <form v-if="renaming" class="flex items-end gap-1.5" @submit.prevent="saveName(sel.file, sel.slim)">
            <div class="min-w-0 flex-auto">
              <label class="label" for="skin-name">Name</label>
              <input id="skin-name" ref="nameInput" v-model="draft" class="input w-full" maxlength="40" />
            </div>
            <AppButton variant="secondary" size="small" @click="renaming = false">Cancel</AppButton>
            <AppButton variant="primary" size="small" type="submit" :disabled="busy || !draft.trim()">Save</AppButton>
          </form>
          <div v-else class="flex items-center gap-2">
            <h2 id="skin-selected" class="mc-name m-0 min-w-0 flex-auto truncate text-lg font-bold" :title="sel.name">{{ sel.name }}</h2>
            <AppButton v-if="sel.file" variant="secondary" size="small" icon="pencil" :aria-label="`Rename ${sel.name}`" @click="startRename(sel.name)">Rename</AppButton>
          </div>
          <div class="mono truncate text-(--muted)">{{ sel.file || "From your Minecraft profile" }}</div>
          <div class="flex flex-wrap items-center gap-2.5">
            <span class="text-sm font-bold">Arms</span>
            <div class="seg" role="group" aria-label="Arm kind">
              <button type="button" :aria-pressed="!sel.slim" :disabled="busy || !sel.file" @click="sel.slim && setArms(sel.file, sel.name, false, sel.wearing)">Classic</button>
              <button type="button" :aria-pressed="sel.slim" :disabled="busy || !sel.file" @click="sel.slim || setArms(sel.file, sel.name, true, sel.wearing)">Slim</button>
            </div>
            <span class="text-xs text-(--muted)">{{ sel.file ? "Pick the one that fits the file" : "Set by your profile" }}</span>
          </div>
          <template v-if="!sel.file">
            <Note kind="info">This is the skin on your Minecraft profile right now. It isn’t in your skins folder, so keep it before you switch to another one.</Note>
            <AppButton variant="primary" icon="check" :disabled="busy" @click="keep"><Spinner v-if="busy" />Keep it</AppButton>
          </template>
          <div v-else class="flex flex-wrap items-center gap-2">
            <StatePill v-if="sel.wearing" tone="ok">Wearing now</StatePill>
            <AppButton v-else variant="primary" :disabled="busy || !playerName" @click="wear(sel.file, sel.name)"><Spinner v-if="busy" />Wear this skin</AppButton>
            <AppButton variant="danger" icon="trash" :disabled="busy" @click="askRemove = true">Remove</AppButton>
          </div>
        </div>
      </section>

      <div class="flex min-w-0 flex-[1_1_340px] flex-col gap-4">
      <section class="card" aria-labelledby="skins-saved">
        <div class="card-head">
          <h2 id="skins-saved" class="card-title mc-name">Saved skins</h2>
          <span class="card-meta">{{ skins.length === 1 ? "1 skin" : `${skins.length} skins` }}</span>
        </div>
        <div v-if="!skins.length" class="px-3.5 pt-3 text-sm">Your skins folder is empty. Keep the skin you wear now, or add a PNG skin file. Skins must be 64 × 64 pixels.</div>
        <div class="skin-grid">
          <div v-for="t in tiles" :key="t.file" class="flex flex-col gap-1.5">
            <button type="button" class="skin-pick" :class="{ 'skin-current': !t.file }" :aria-pressed="t.file === sel.file" @click="selected = t.file">
              <span class="tile-stage"><SkinFigure class="tile-fig" :src="t.picture" :slim="t.slim" :height="109" /></span>
              <span class="mc-name max-w-full truncate font-bold">{{ t.name }}</span>
              <span class="text-xs opacity-85">{{ !t.file ? "Not saved yet" : t.slim ? "Slim arms" : "Classic arms" }}</span>
              <StatePill v-if="t.wearing" tone="ok" class="absolute top-1.5 right-1.5">Wearing</StatePill>
            </button>
            <AppButton v-if="!t.file" variant="primary" size="small" :disabled="busy" @click="keep">Keep it</AppButton>
          </div>
        </div>
      </section>

      <section v-if="asking" class="card" aria-busy="true" aria-label="Capes, loading">
        <div class="card-head"><h2 class="card-title mc-name">Capes</h2></div>
        <div class="px-3"><Skeleton :rows="[[['118px', '130px'], ['118px', '130px'], ['118px', '130px']]]" /></div>
      </section>
      <section v-else-if="current?.capes.length" class="card" aria-labelledby="skins-capes">
        <div class="card-head">
          <h2 id="skins-capes" class="card-title mc-name">Capes</h2>
          <AppButton v-if="capeDiffers" variant="primary" size="small" :disabled="busy" @click="wearCape"><Spinner v-if="busy" />{{ shownCape ? "Wear this cape" : "Wear no cape" }}</AppButton>
          <span v-else class="card-meta">{{ current.capes.length === 1 ? "1 cape" : `${current.capes.length} capes` }}</span>
        </div>
        <div class="skin-grid">
          <button type="button" class="skin-pick" :aria-pressed="!shownCape" @click="pickedCape = null">
            <span class="cape-pic cape-none" aria-hidden="true" />
            <span class="mc-name font-bold">No cape</span>
            <StatePill v-if="!cape" tone="ok" class="absolute top-1.5 right-1.5">Wearing</StatePill>
          </button>
          <button v-for="c in current.capes" :key="c.id" type="button" class="skin-pick" :aria-pressed="c.id === shownCape?.id" @click="pickedCape = c.id">
            <span class="cape-pic" aria-hidden="true" :style="{ backgroundImage: `url(${JSON.stringify(c.url)})` }" />
            <span class="mc-name max-w-full truncate font-bold">{{ c.name }}</span>
            <StatePill v-if="c.active" tone="ok" class="absolute top-1.5 right-1.5">Wearing</StatePill>
          </button>
        </div>
      </section>
      </div>
    </div>
  </div>
  <ConfirmDialog v-if="sel" :open="askRemove" :title="`Remove ${sel.name}?`" action="Remove skin" @cancel="askRemove = false" @confirm="remove(sel.file, sel.name)">
    This deletes <strong class="mono">{{ sel.file }}</strong> from your skins folder and takes it out of the index.
    <template v-if="sel.wearing"> You keep wearing it in game until you pick another skin.</template>
  </ConfirmDialog>
</template>
