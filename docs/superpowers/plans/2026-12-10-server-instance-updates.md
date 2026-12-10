# Server instance updates Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A desktop notification when a server's instance is behind the server, and a button on the server page that makes or updates the instance without starting the game.

**Architecture:** Both features hang on one pure rule in `src/logic/servers.ts` that says what a server runs that the instance does not. The notification is sent from the window after each refresh of the server list, with what was already told kept in `localStorage`. The button calls a new `sync` command that wraps the core's existing `join::sync`.

**Tech Stack:** Vue 3 and TypeScript (Vitest), Tauri 2 with `tauri-plugin-notification`, Rust.

**Spec:** `docs/superpowers/specs/2026-12-10-server-instance-updates.md`

## Global Constraints

- No new requests to a panel: only what the server list already carries is compared.
- An unknown value (null) on either side is never a difference.
- One notification per server per change, also across restarts.
- Nothing runs while the launcher is closed; no setting to turn notifications off.
- Version 0.5.5, with lines under Added in `CHANGELOG.md`.
- Comments: three lines at most, only for a non-obvious why.

## Review Focus

- A panel that does not answer in one refresh: what was told about its servers is kept, so its servers are not told again when it answers.
- A pack server whose version the panel does not know (`modpack.version` null): no notification, button hidden when an instance exists.
- `localStorage` holding something that is not the expected object: treated as nothing told, never a crash.
- The notification plugin refusing or missing permission: the refresh still succeeds.
- Sync while that instance's game runs: refused as Join is, with the same message.

---

### Task 1: The rule, the memory and the polling

**Files:**
- Modify: `src/logic/servers.ts`, `src/logic/servers.test.ts`, `src/App.vue`

**Interfaces:**
- Produces:
  - `needsUpdate(i: Instance | null, s: Server): string | null`: what the server runs that the instance does not, as words for a sentence: `"pack version 1.3.8"`, `"Minecraft 26.4"` or `"Fabric 0.20.1"`; null when nothing differs, there is no instance, or the instance is not this kind of server instance.
  - `syncLabel(i: Instance | null, s: Server): "Create instance" | "Update instance" | null`
  - `tell(told: Record<string, string>, seen: Array<{ key: string; name: string; runs: string | null }>): { notes: Array<{ title: string; body: string }>; told: Record<string, string> }`
  - `mayPoll(games: number, working: boolean, sinceLastMs: number, floorMs: number): boolean`
  - `pollServers(): () => void`

- [ ] **Step 1: Write the failing tests** in `servers.test.ts`
  - `needsUpdate`: pack instance `1.3.7` against server pack `1.3.8` with `version_name: "1.3.8"` gives `"pack version 1.3.8"`; the same with the server's pack version null gives null; a pack instance never reports the game version. A non-pack instance on `26.3` against `game_version: "26.4"` gives `"Minecraft 26.4"`; with equal game version and loader `fabric 0.20.0` against `0.20.1` gives `"Fabric 0.20.1"`; a null loader version on either side gives null; no instance gives null; an equal instance gives null.
  - `syncLabel`: no instance gives `"Create instance"`, a behind one `"Update instance"`, a right one null.
  - `tell`: a behind server not yet told gives one note with title `"Homestead has an update"` and body `"The server now runs pack version 1.3.8. Update the instance on its page, or join."` and remembers it; told again with the same `runs` gives no note; a different `runs` gives a note; `runs: null` forgets the key; a key absent from `seen` is kept.
  - `mayPoll`: update the existing test to the four-argument form, dropping the hidden and minimized cases.
- [ ] **Step 2: Run** `npx vitest run src/logic/servers.test.ts`; expected: fails on the missing exports.
- [ ] **Step 3: Implement** the four functions. A pack instance (`i.source.kind === "server"` with `i.source.pack`) compares the pack version only; otherwise game version first, then loader. `pollServers` loses its `minimized` argument; `App.vue` calls `pollServers()`.
- [ ] **Step 4: Run** the same command; expected: pass. Run `npx vue-tsc --noEmit`.

### Task 2: Send the notification

**Files:**
- Modify: `package.json`, `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/logic/servers.ts`

**Interfaces:**
- Consumes: `needsUpdate`, `tell`, `instanceFor`, `serverKey` from Task 1.

- [ ] **Step 1: Add the plugin:** `npm install @tauri-apps/plugin-notification`, `cargo add tauri-plugin-notification@2` in `src-tauri`, `.plugin(tauri_plugin_notification::init())` in `lib.rs`, and `"notification:default"` in the capability.
- [ ] **Step 2: Implement** `tellUpdates(): Promise<void>` in `servers.ts`: for every server of an answering panel, `needsUpdate` against its instance from `instances()`; `tell` with the object read from `localStorage` key `told-updates` (anything unreadable is `{}`); save the answer; send each note with `sendNotification` after `isPermissionGranted()` or `requestPermission()`. Every failure is swallowed. `loadServers` calls it after a successful load without awaiting it.
- [ ] **Step 3: Run** `npx vitest run` and `npx vue-tsc --noEmit`; expected: pass.

### Task 3: The sync command and the button

**Files:**
- Modify: `src-tauri/src/instances.rs`, `src-tauri/src/lib.rs`, `src/api.ts`, `src/logic/servers.ts`, `src/views/ServerView.vue`

**Interfaces:**
- Consumes: `syncLabel` from Task 1; `core_join::sync(client, paths, panel, slug, progress) -> Result<(Instance, Server, Vec<Manual>)>`.
- Produces: Tauri command `sync(panel_id, slug) -> Instance`; `sync(panelId: string, slug: string): Promise<Instance>` in `api.ts`; `syncServer(panel: Panel, s: Server): Promise<boolean>` in `servers.ts`.

- [ ] **Step 1: Implement the command** beside `join`, with the same claims and the same refusal while the instance's game runs, and without asking for the Minecraft account. The claims the two share move into one helper. Register it in `lib.rs`.
- [ ] **Step 2: Implement `syncServer`** beside `joinServer`: through `withProgress` under the server's key; opens the instance when `manual` is not empty; refreshes the server list afterwards so the told update is forgotten.
- [ ] **Step 3: The button** in `ServerView.vue`, secondary, between "Open instance" and Join, shown when `syncLabel` is not null, disabled while anything is being prepared; afterwards `findInstance()`.
- [ ] **Step 4: Run** `cargo test --locked` for the workspace, `npx vitest run`, `npx vue-tsc --noEmit` and the project's lint.

### Task 4: Version and changelog

**Files:**
- Modify: every file that names `0.5.4` as the launcher's version, `CHANGELOG.md`

- [ ] **Step 1:** Raise the version to 0.5.5 and add its section with today's date, two lines under Added, and the compare link.
- [ ] **Step 2:** Run the full checks of `README.md` once more, then build the window (`npm run tauri build -- --no-bundle --config src-tauri/tauri.local.json`) and try both features against a real server.
