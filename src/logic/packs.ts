import type { Catalogue, ModHit, PackVersion } from "../api";
import { loaderName } from "./servers";

export function packVersionText(v: PackVersion): string {
  const loaders = v.loaders.filter((l) => l !== "quilt").map(loaderName);
  const kind = v.version_type && v.version_type !== "release" ? ` (${v.version_type})` : "";
  return [`${v.name}${kind}`, v.game_versions.length > 0 && `Minecraft ${v.game_versions.join(", ")}`, ...loaders].filter(Boolean).join(" · ");
}

export const catalogues: { value: Catalogue; label: string }[] = [
  { value: "modrinth", label: "Modrinth" },
  { value: "ftb", label: "FTB" },
  { value: "curseforge", label: "CurseForge" },
];

export const catalogueLabel = (c: string): string => catalogues.find((x) => x.value === c)?.label ?? c;

// A pack's own page in its catalogue.
export function packPage(c: Catalogue, h: Pick<ModHit, "project_id" | "slug">): string {
  if (c === "ftb") return `https://www.feed-the-beast.com/modpacks/${h.project_id}-${h.slug}`;
  return c === "curseforge" ? `https://www.curseforge.com/minecraft/modpacks/${h.slug}` : `https://modrinth.com/project/${h.project_id}`;
}

// Said before an install: what only shows after it would surprise.
export const catalogueNote = (c: Catalogue): string | null =>
  c === "curseforge"
    ? "CurseForge only answers to a key, so Portal asks through a panel you linked. Some mods there may not be downloaded by a launcher: after the install, the instance lists those to fetch by hand."
    : c === "ftb"
      ? "A few mods in FTB packs may not be downloaded by a launcher: after the install, the instance lists those to fetch by hand."
      : null;

// The newest release; a pack that has only betas gives its newest.
export const defaultPackVersion = (list: PackVersion[]): string => (list.find((v) => v.version_type === "release") ?? list[0])?.id ?? "";
