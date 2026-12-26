import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { normalizeError } from "./logic/errors";

export type { CommandError } from "./logic/errors";
import type { CommandError } from "./logic/errors";

const invoke = <T>(command: string, args?: Record<string, unknown>): Promise<T> =>
  tauriInvoke<T>(command, args).catch((e) => {
    throw normalizeError(e);
  });

export interface LastPlayed {
  started_at: number;
  seconds: number;
}

export interface PackRef {
  catalogue: string;
  project: string;
  version: string;
  version_name: string | null;
  name?: string | null;
}

export type Source =
  | { kind: "manual" }
  | { kind: "pack"; pack: PackRef }
  | { kind: "server"; panel: string; server: string; pack: PackRef | null };

export interface Manual {
  path: string;
  name: string;
  page: string;
  sha1: string | null;
}

export interface Loader {
  kind: "fabric" | "neoforge" | "forge" | "horizon";
  version: string | null;
}

export interface ManagedFile {
  path: string;
  sha1: string;
}

export interface Instance {
  id: string;
  name: string;
  minecraft: string;
  loader: Loader | null;
  source: Source;
  managed: ManagedFile[];
  memory_mb: number | null;
  last_played: LastPlayed | null;
  played_seconds: number;
  manual: Manual[];
  skipped: string[];
  picture: string | null;
  own_picture: boolean;
  java_args: string;
  server_java_args: string[];
  refused_java_args: string[];
}

export type ContentKind = "mod" | "resourcepack" | "shader";

export interface ModFile {
  name: string;
  size: number;
  managed: boolean;
}

export interface ModHit {
  project_id: string;
  slug: string;
  title: string;
  description: string;
  icon: string | null;
  downloads: number;
  author: string;
}

export interface ModSearch {
  hits: ModHit[];
  more: boolean;
}

export interface InstalledMod {
  file: string;
  managed: boolean;
  project: string | null;
  title: string | null;
  icon: string | null;
  update: boolean;
  disabled: boolean;
}

export interface ModInstall {
  installed: string[];
  failed: { name: string; reason: string }[];
}

export interface Unreadable {
  folder: string;
}

export interface Listing {
  instances: Instance[];
  unreadable: Unreadable[];
}

export interface Progress {
  step: number;
  steps: number;
  stage: string;
  done: number;
  total: number;
}

export interface GameExited {
  instance: string;
  code: number | null;
}

export const instances = () => invoke<Listing>("instances");
export const instanceGet = (id: string) => invoke<Instance>("instance_get", { id });
export const instanceMods = (id: string, kind: ContentKind) => invoke<ModFile[]>("instance_mods", { id, kind });
export const instanceCreate = (name: string, minecraft: string, loader: string | null) =>
  invoke<Instance>("instance_create", { name, minecraft, loader });
export const instanceRename = (id: string, name: string) => invoke<Instance>("instance_rename", { id, name });
export const instanceDuplicate = (id: string, name: string) => invoke<Instance>("instance_duplicate", { id, name });
export const instanceSetVersion = (id: string, minecraft: string, loader: string | null) =>
  invoke<Instance>("instance_set_version", { id, minecraft, loader });
export const instanceDelete = (id: string) => invoke<void>("instance_delete", { id });
export const instanceAddMod = (id: string, kind: ContentKind) => invoke<boolean>("instance_add_mod", { id, kind });
export const instanceRemoveMod = (id: string, kind: ContentKind, name: string) => invoke<void>("instance_remove_mod", { id, kind, name });
export const instanceSetJavaArgs = (id: string, args: string) => invoke<Instance>("instance_set_java_args", { id, args });
export const instanceSetMemory = (id: string, mb: number) => invoke<Instance>("instance_set_memory", { id, mb });
export const modsSearch = (id: string, kind: ContentKind, query: string, offset: number) => invoke<ModSearch>("mods_search", { id, kind, query, offset });
export const modsInstalled = (id: string, kind: ContentKind) => invoke<InstalledMod[]>("mods_installed", { id, kind });
export const modsInstall = (id: string, kind: ContentKind, project: string) => invoke<ModInstall>("mods_install", { id, kind, project });
export const modsUpdateAll = (id: string, kind: ContentKind) => invoke<ModInstall>("mods_update_all", { id, kind });
export interface PackVersion {
  id: string;
  name: string;
  game_versions: string[];
  loaders: string[];
  version_type: string;
}

// Where a pack is installed from without a server; CurseForge is asked through a linked panel.
export type Catalogue = "modrinth" | "ftb" | "curseforge";
export type PackSort = "relevance" | "downloads" | "newest" | "updated";
export const packsSearch = (catalogue: Catalogue, query: string, sort: PackSort, offset: number) =>
  invoke<ModSearch>("packs_search", { catalogue, query, sort, offset });
// An instance made by the command line has no project: its version finds it.
export const packVersions = (catalogue: Catalogue, project: string, version: string) => invoke<PackVersion[]>("pack_versions", { catalogue, project, version });
export const packInstall = (catalogue: Catalogue, name: string, project: string, version: string, versionName: string | null, picture: string | null) =>
  invoke<Instance>("pack_install", { catalogue, name, project, version, versionName, picture });
export const packUpdate = (id: string, version: string, versionName: string | null) => invoke<Instance>("pack_update", { id, version, versionName });
export const instanceSetPicture =(id: string, picture: string | null) => invoke<Instance>("instance_set_picture", { id, picture });
export const instanceCheckManual = (id: string) => invoke<Instance>("instance_check_manual", { id });
export const instanceDropOwn = (id: string, path: string) => invoke<Instance>("instance_drop_own", { id, path });
export interface LogSection {
  name: string;
  text: string;
}

export const instanceLog = (id: string) => invoke<LogSection[]>("instance_log", { id });
export const instanceLaunch =(id: string) => invoke<Instance>("instance_launch", { id });
export interface Joined {
  instance: Instance;
  joined: boolean;
}

export const join = (panelId: string, slug: string) => invoke<Joined>("join", { panelId, slug });
// What a join installs, without starting the game.
export const sync = (panelId: string, slug: string) => invoke<Instance>("sync", { panelId, slug });
// `server` is the panel's id and the server's slug a click on the notification opens.
export const notify = (title: string, body: string, server: [string, string] | null) => invoke<void>("notify", { title, body, server });
export const onOpenServer = (cb: (panel: string, slug: string) => void): Promise<UnlistenFn> =>
  listen<[string, string]>("open-server", (e) => cb(e.payload[0], e.payload[1]));
export interface Defaults {
  min_memory_mb: number;
  max_memory_mb: number;
  default_memory_mb: number;
}

export const defaults = () => invoke<Defaults>("defaults");
export interface Running {
  instance: string;
  started_at: number;
}

export const running = () => invoke<Running[]>("running");
export type MinecraftVersion = { id: string; snapshot: boolean };
// The installed Bedrock version, or null when the Microsoft Store has not installed it.
export const bedrockInstalled = () => invoke<string | null>("bedrock_installed");
export const bedrockStart = () => invoke<void>("bedrock_start");
export const loaderVersions = (minecraft: string, loader: string) => invoke<string[]>("loader_versions", { minecraft, loader });
export const minecraftVersions = () => invoke<MinecraftVersion[]>("minecraft_versions");
export const packImport = () => invoke<Instance | null>("pack_import");
export const instanceExport = (id: string) => invoke<string | null>("instance_export", { id });
export const openGameFolder = (id: string, folder: "screenshots" | "saves") => invoke<void>("open_game_folder", { id, folder });
export interface World {
  name: string;
  bytes: number;
  played_at: number;
}
export interface WorldCopy {
  id: string;
  world: string;
  // The pack version the worlds were played on; null for a copy made by hand.
  pack: string | null;
  bytes: number;
  made_at: number;
}
export interface Worlds {
  worlds: World[];
  copies: WorldCopy[];
}
export const instanceCopySettings = (id: string, from: string) => invoke<void>("instance_copy_settings", { id, from });
export const worldsList = (id: string) => invoke<Worlds>("worlds_list", { id });
export const worldsChange = (id: string, action: "back_up" | "restore" | "delete" | "delete_copy", name: string) =>
  invoke<Worlds>("worlds_change", { id, action, name });
export const openModsFolder = (id: string, kind: ContentKind) => invoke<void>("open_mods_folder", { id, kind });
export const openInstanceFolder = (id: string) => invoke<void>("open_instance_folder", { id });

export const onProgress = (cb: (p: Progress) => void): Promise<UnlistenFn> =>
  listen<Progress>("progress", (e) => cb(e.payload));
export const onGameExited = (cb: (e: GameExited) => void): Promise<UnlistenFn> =>
  listen<GameExited>("game-exited", (e) => cb(e.payload));

export interface Panel {
  id: string;
  address: string;
  name: string;
}

export interface Modpack {
  catalogue: string;
  project: string;
  version: string | null;
  version_name: string | null;
}

export interface ServerLoader {
  name: string;
  version: string | null;
}

export interface Players {
  online: number;
  max: number;
  names: string[];
}

export interface Server {
  slug: string;
  name: string;
  hostname: string;
  state: string;
  game_version: string | null;
  modpack: Modpack | null;
  loader: ServerLoader | null;
  players: Players | null;
  picture: string | null;
  detail: string | null;
  // The server's web map, https only; null when it has none or the panel is older than 1.9.12.
  map: string | null;
}

export interface PanelServers {
  panel: Panel;
  servers: Server[];
  error: CommandError | null;
}

export interface PairingView {
  pairing: number;
  code: string;
  address: string;
  approve_at: string;
  sign_in: boolean;
  expires_at: string;
  interval: number;
}

export interface Linked {
  panel: Panel;
  missing: string[];
}

export interface Settings {
  discord: boolean;
  account_name: string | null;
  hide_while_playing: boolean;
  // The id of the linked panel CurseForge is asked through; null asks each in turn.
  curseforge_panel: string | null;
  // What an instance without a memory of its own gets; null is Portal's own default.
  default_memory_mb: number | null;
}

export interface DeviceCode {
  user_code: string;
  verification_uri: string;
  expires_in: number;
  interval: number;
}

export const servers = () => invoke<PanelServers[]>("servers");
export const panels = () => invoke<Panel[]>("panels");
export const panelPairStart = (address: string, allowHttp: boolean) =>
  invoke<PairingView>("panel_pair_start", { address, allowHttp });
export const openPairingPage = () => invoke<void>("open_pairing_page");
export const panelPairPoll = (number: number) => invoke<Linked | null>("panel_pair_poll", { number });
export const panelPairCancel = (number: number) => invoke<void>("panel_pair_cancel", { number });
export const panelRemove = (id: string) => invoke<void>("panel_remove", { id });
export const settingsGet = () => invoke<Settings>("settings_get");
export const settingsSet = (s: Pick<Settings, "discord" | "hide_while_playing" | "curseforge_panel" | "default_memory_mb">) =>
  invoke<Settings>("settings_set", {
    discord: s.discord, hideWhilePlaying: s.hide_while_playing, curseforgePanel: s.curseforge_panel, defaultMemoryMb: s.default_memory_mb,
  });
export const openPage = (url: string) => invoke<void>("open_page", { url });
export const accountSignInStart = () => invoke<DeviceCode>("account_sign_in_start");
export const accountSignInPoll = () => invoke<string | null>("account_sign_in_poll");
export interface Cape {
  id: string;
  name: string;
  url: string;
  active: boolean;
}
export interface Skin {
  url: string | null;
  slim: boolean;
  capes: Cape[];
}
export const accountSkin = () => invoke<Skin>("account_skin");
export const accountSetCape = (id: string | null) => invoke<Skin>("account_set_cape", { id });
export interface SavedSkin {
  file: string;
  name: string;
  slim: boolean;
  texture: string | null;
  picture: string;
}
export const skinsList = () => invoke<{ folder: string; skins: SavedSkin[] }>("skins_list");
export const skinsAdd = () => invoke<SavedSkin | null>("skins_add");
export const skinsUpdate = (file: string, name: string, slim: boolean) => invoke<SavedSkin>("skins_update", { file, name, slim });
export const skinsRemove = (file: string) => invoke<void>("skins_remove", { file });
export const skinsWear = (file: string) => invoke<Skin>("skins_wear", { file });
export const skinsKeepCurrent = () => invoke<SavedSkin>("skins_keep_current");
export const openSkinsFolder = () => invoke<void>("open_skins_folder");
export const accountSignOut = () => invoke<void>("account_sign_out");

export const appVersion = () => invoke<string>("app_version");
export const updateCheck = () => invoke<string | null>("update_check");
export const updateInstall = () => invoke<void>("update_install");
