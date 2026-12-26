import type { ContentKind, Instance, InstalledMod, Loader, ModFile, ModInstall, PackRef, Panel } from "../api";
import { count, minecraftText } from "./format";
import { isHorizon, loaderText } from "./instances";
import { loaderName } from "./servers";

export type ModFilter = "all" | "pack" | "own";

// Own mods first, then pack mods, each in the core's order (the sort is stable).
export const orderMods = (mods: ModFile[]): ModFile[] => [...mods].sort((a, b) => Number(a.managed) - Number(b.managed));

export function filterMods(mods: ModFile[], f: ModFilter, q: string): ModFile[] {
  const needle = q.trim().toLowerCase();
  return mods.filter((m) => (f === "all" || (f === "pack") === m.managed) && m.name.toLowerCase().includes(needle));
}

export function modCounts(mods: ModFile[]): { all: number; pack: number; own: number } {
  const pack = mods.filter((m) => m.managed).length;
  return { all: mods.length, pack, own: mods.length - pack };
}

export const kindWords: Record<ContentKind, { title: string; one: string; many: string }> = {
  mod: { title: "Mods", one: "mod", many: "mods" },
  resourcepack: { title: "Resource packs", one: "resource pack", many: "resource packs" },
  shader: { title: "Shaders", one: "shader", many: "shaders" },
};

export const modsText = (n: number, kind: ContentKind = "mod"): string => `${n} ${n === 1 ? kindWords[kind].one : kindWords[kind].many}`;

export const noModsText = (q: string, kind: ContentKind = "mod"): string =>
  q.trim() ? `No ${kindWords[kind].one} matches “${q}”.` : `No ${kindWords[kind].many} here.`;

export const instancePack = (i: Instance): PackRef | null => (i.source.kind === "manual" ? null : i.source.pack);

// Without the modpack: that has a line of its own on the instance's page.
export function instanceSummary(i: Instance, panels: Panel[]): string {
  const s = i.source;
  return [
    minecraftText(i.minecraft),
    i.loader && loaderText(i.loader),
    s.kind === "server" && `from ${i.name} on ${panels.find((p) => p.id === s.panel)?.name ?? s.panel}`,
  ]
    .filter(Boolean)
    .join(" · ");
}

export const handHeading = (n: number): string => `${n} file${n === 1 ? "" : "s"} to download by hand`;

// Where a file to download by hand belongs, and the folders all of them need.
const handKinds: Record<string, ContentKind> = { mods: "mod", resourcepacks: "resourcepack", shaderpacks: "shader" };
export const handFolder = (path: string): string => path.split("/")[0];
export const handFolders = (paths: string[]): { folder: string; kind: ContentKind }[] =>
  [...new Set(paths.map(handFolder))].filter((f) => f in handKinds).map((folder) => ({ folder, kind: handKinds[folder] }));

export const skippedHeading = (n: number): string =>
  n === 1 ? "The last sync kept 1 file of yours instead of the pack’s" : `The last sync kept ${n} files of yours instead of the pack’s`;

export const skippedName = (path: string): string => path.replace(/^mods\//, "");

// Only an https address is shown as a link; the backend refuses anything else as well.
export const isHttps = (url: string): boolean => /^https:\/\//i.test(url);

export function deleteBody(i: Instance, mods: ModFile[] | null): string {
  let what = "its mods";
  if (mods) {
    const { all, own } = modCounts(mods);
    what = `${modsText(all)}${own > 0 ? ` (including your ${own} own)` : ""}`;
  }
  const again = i.source.kind === "server" ? ` You can always join the ${i.name} server again to get a fresh copy.` : "";
  return `This removes the whole instance folder: ${what}, its configs, and its saved worlds. It can’t be undone.${again}`;
}

// The MB that was typed, within what the machine has; null when it isn't a number.
export const memoryFromText = (text: string, min: number, max: number): number | null => {
  const mb = Number(text);
  return text.trim() === "" || !Number.isFinite(mb) ? null : Math.min(max, Math.max(min, Math.round(mb)));
};

export type ResultControl = "install" | "pack" | "installed" | "update" | "disabled";

export function resultControl(project: string, installed: InstalledMod[] | null): ResultControl {
  const mine = (installed ?? []).filter((m) => m.project === project);
  if (mine.some((m) => m.managed)) return "pack";
  if (mine.length === 0) return "install";
  if (mine.every((m) => m.disabled)) return "disabled";
  return mine.some((m) => m.update) ? "update" : "installed";
}

export const modIcon = (m: ModFile, known: InstalledMod[] | null): string | null => known?.find((x) => x.file === m.name)?.icon ?? null;

// Where an instance's mods come from: Horizon has its own registry.
export const modSource = (l: Loader | null): string => (isHorizon(l) ? "Horizon" : "Modrinth");

// Modrinth sends its address on to the project's own page, whatever its kind.
export const projectPage = (l: Loader | null, project: string) =>
  isHorizon(l) ? `https://playhorizon.dev/mods/${project}` : `https://modrinth.com/project/${project}`;

export function modPage(m: ModFile, known: InstalledMod[] | null, l: Loader | null): string | null {
  const project = known?.find((x) => x.file === m.name)?.project;
  return project ? projectPage(l, project) : null;
}

export function updatableMod(m: ModFile, known: InstalledMod[] | null): InstalledMod | undefined {
  const k = m.managed ? undefined : known?.find((x) => x.file === m.name);
  return k?.update && k.project ? k : undefined;
}

export const updatableCount = (mods: ModFile[], known: InstalledMod[] | null): number => mods.filter((m) => updatableMod(m, known)).length;

export function updatedSentence(o: ModInstall): string {
  return [
    o.installed.length > 0 && `Updated ${modsText(o.installed.length)}.`,
    ...o.failed.map((f) => (f.reason.startsWith("The old file") ? f.reason : `${f.name} was not updated: ${f.reason}.`)),
  ]
    .filter(Boolean)
    .join(" ");
}

export function installedSentence(o: ModInstall): string {
  const needed = o.installed.length - 1;
  return [
    o.installed.length > 0 && `Installed ${o.installed[0]}${needed > 0 ? ` and ${modsText(needed)} it needs` : ""}.`,
    ...o.failed.map((f) => (f.reason.startsWith("The old file") ? f.reason : `${f.name} was not installed: ${f.reason}.`)),
  ]
    .filter(Boolean)
    .join(" ");
}

// Only a mod is made for a loader.
export const noResultsText = (l: Loader | null, minecraft: string, kind: ContentKind = "mod"): string =>
  `No ${kindWords[kind].many} found for ${kind === "mod" && l ? `${loaderName(l.kind)} on ` : ""}Minecraft ${minecraft}.`;

export const downloadsText = (n: number): string => `${count(n)} download${n === 1 ? "" : "s"}`;

export function browseNote(i: Instance, kind: ContentKind = "mod"): string | null {
  if (kind === "shader") return "Shaders only show in the game with a shader mod such as Iris, or with OptiFine.";
  return kind === "mod" && !i.loader ? "Mods need a mod loader, and this instance has none." : null;
}
