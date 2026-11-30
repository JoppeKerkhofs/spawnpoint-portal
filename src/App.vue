<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, watch } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { onGameExited, settingsGet } from "./api";
import Sidebar from "./components/Sidebar.vue";
import StatusBar from "./components/StatusBar.vue";
import TitleBar from "./components/TitleBar.vue";
import InstanceView from "./views/InstanceView.vue";
import InstancesView from "./views/InstancesView.vue";
import AccountView from "./views/AccountView.vue";
import PanelsView from "./views/PanelsView.vue";
import ServerView from "./views/ServerView.vue";
import ServersView from "./views/ServersView.vue";
import SkinsView from "./views/SkinsView.vue";
import { pollServers } from "./logic/servers";
import { checkForUpdate } from "./logic/update";
import { gameExited, loadPlaying, openInstanceId, playerName, view } from "./logic/operation";

// Moves focus to the new view's h1 so a screen reader hears where it is.
watch([view, openInstanceId], () => nextTick(() => document.querySelector<HTMLElement>(".main h1")?.focus()));

let unlisten: (() => void) | undefined;
const stopPolling = pollServers(() => getCurrentWindow().isMinimized());
onMounted(async () => {
  settingsGet().then(
    (s) => (playerName.value = s.account_name ?? ""),
    () => {}, // The footer stays empty; the Account view reports a failing settings call itself.
  );
  try {
    unlisten = await onGameExited((e) => gameExited(e.instance, e.code));
  } catch {
    // A game that exits then stays "Playing" until the window reloads.
  }
  loadPlaying();
  checkForUpdate(false);
});
onUnmounted(() => {
  unlisten?.();
  stopPolling();
});
</script>

<template>
  <div class="win">
    <TitleBar />
    <div class="shell-body">
      <Sidebar />
      <main class="main">
        <ServersView v-if="view === 'servers'" />
        <InstancesView v-else-if="view === 'instances'" />
        <InstanceView v-else-if="view === 'instance'" :key="openInstanceId ?? undefined" />
        <ServerView v-else-if="view === 'server'" />
        <PanelsView v-else-if="view === 'panels'" />
        <SkinsView v-else-if="view === 'skins'" />
        <AccountView v-else />
      </main>
    </div>
    <StatusBar />
  </div>
</template>
