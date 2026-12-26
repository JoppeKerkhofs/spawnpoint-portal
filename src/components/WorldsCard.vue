<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { openGameFolder, worldsChange, worldsList, type CommandError, type World, type WorldCopy, type Worlds } from "../api";
import { errorText } from "../logic/format";
import { copyLabel, restoreBody, sizeText, whenText } from "../logic/worlds";
import AppButton from "./AppButton.vue";
import ConfirmDialog from "./ConfirmDialog.vue";
import Note from "./Note.vue";

// "disabled" is true while the game runs or Portal works on the instance: its worlds are in use then.
const props = defineProps<{ id: string; disabled: boolean }>();

const all = ref<Worlds | null>(null);
const error = ref<CommandError | null>(null);
const working = ref(false);
const deleting = ref<World | null>(null);
const restoring = ref<WorldCopy | null>(null);
const dropping = ref<WorldCopy | null>(null);

const load = () =>
  worldsList(props.id).then(
    (w) => ((all.value = w), (error.value = null)),
    (e) => (error.value = e as CommandError),
  );

async function change(action: "back_up" | "restore" | "delete" | "delete_copy", name: string) {
  deleting.value = restoring.value = dropping.value = null;
  working.value = true;
  error.value = null;
  try {
    all.value = await worldsChange(props.id, action, name);
  } catch (e) {
    error.value = e as CommandError;
  }
  working.value = false;
}

// A game that just closed may have made or changed a world.
watch(() => props.disabled, (now, before) => before && !now && load());
onMounted(load);
</script>

<template>
  <section class="card" aria-labelledby="worlds-heading">
    <div class="card-head flex-wrap">
      <h2 id="worlds-heading" class="card-title mc-name">Worlds</h2>
      <span class="card-meta">Your singleplayer worlds, and the copies of them.</span>
      <span class="flex-1" />
      <AppButton variant="secondary" size="small" icon="folder" @click="openGameFolder(id, 'saves').catch((e) => (error = e))">Saves folder</AppButton>
    </div>
    <div v-if="error" class="px-4 pt-3" role="alert">
      <Note kind="err">{{ errorText(error) }}</Note>
    </div>
    <template v-if="all">
      <div v-for="w in all.worlds" :key="w.name" class="row">
        <span class="min-w-0 flex-1 truncate font-bold" :title="w.name">{{ w.name }}</span>
        <span class="shrink-0 text-xs text-(--muted)">Last played {{ whenText(w.played_at) }}</span>
        <span class="tabular w-20 shrink-0 text-right text-xs text-(--muted)">{{ sizeText(w.bytes) }}</span>
        <span class="flex shrink-0 gap-1.5">
          <AppButton variant="secondary" size="small" :disabled="disabled || working" :aria-label="`Back up ${w.name}`" @click="change('back_up', w.name)">
            Back up
          </AppButton>
          <AppButton variant="danger" size="small" :disabled="disabled || working" :aria-label="`Delete ${w.name}`" @click="deleting = w">Delete</AppButton>
        </span>
      </div>
      <div v-if="all.worlds.length === 0" class="row justify-center text-(--muted)">No worlds here yet.</div>

      <template v-if="all.copies.length">
        <div class="card-head">
          <h3 class="card-title mc-name">Copies</h3>
          <span class="card-meta">Made before a pack update (the newest three are kept) or by hand (kept until you delete them).</span>
        </div>
        <div v-for="c in all.copies" :key="c.id" class="row">
          <span class="min-w-0 flex-1">
            <span class="block truncate font-bold" :title="c.world">{{ c.world }}</span>
            <span class="block truncate text-xs text-(--muted)">{{ copyLabel(c) }} · {{ whenText(c.made_at) }}</span>
          </span>
          <span class="tabular w-20 shrink-0 text-right text-xs text-(--muted)">{{ sizeText(c.bytes) }}</span>
          <span class="flex shrink-0 gap-1.5">
            <AppButton variant="secondary" size="small" :disabled="disabled || working" :aria-label="`Restore the copy of ${c.world} of ${whenText(c.made_at)}`" @click="restoring = c">
              Restore
            </AppButton>
            <AppButton variant="danger" size="small" :disabled="working" :aria-label="`Delete the copy of ${c.world} of ${whenText(c.made_at)}`" @click="dropping = c">
              Delete
            </AppButton>
          </span>
        </div>
      </template>
    </template>
  </section>

  <ConfirmDialog :open="deleting !== null" :title="`Delete the world ${deleting?.name}?`" action="Delete world" @confirm="change('delete', deleting!.name)" @cancel="deleting = null">
    This deletes <span class="font-bold">{{ deleting?.name }}</span> from the saves folder. Copies of it stay; without one it can’t be undone.
  </ConfirmDialog>
  <ConfirmDialog :open="restoring !== null" :title="`Restore ${restoring?.world}?`" action="Restore" @confirm="change('restore', restoring!.id)" @cancel="restoring = null">
    {{ restoring && all ? restoreBody(restoring, all.worlds) : "" }}
  </ConfirmDialog>
  <ConfirmDialog :open="dropping !== null" title="Delete this copy?" action="Delete copy" @confirm="change('delete_copy', dropping!.id)" @cancel="dropping = null">
    This deletes the copy of <span class="font-bold">{{ dropping?.world }}</span> of {{ dropping ? whenText(dropping.made_at) : "" }}. The world itself stays. It can’t be undone.
  </ConfirmDialog>
</template>
