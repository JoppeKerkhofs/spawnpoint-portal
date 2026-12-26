import { expect, test } from "vitest";
import type { PackVersion } from "../api";
import { catalogueLabel, catalogueNote, defaultPackVersion, packPage, packVersionText } from "./packs";

const v = (id: string, version_type: string, loaders = ["fabric"]): PackVersion => ({ id, name: `${id}.0`, game_versions: ["1.21.1"], loaders, version_type });

test("a pack version reads as its number, game version and loader", () => {
  expect(packVersionText(v("2", "release"))).toBe("2.0 · Minecraft 1.21.1 · Fabric");
  expect(packVersionText(v("3", "beta", ["quilt", "neoforge"]))).toBe("3.0 (beta) · Minecraft 1.21.1 · NeoForge");
  expect(packVersionText({ ...v("1", ""), game_versions: [], loaders: [] })).toBe("1.0");
});

test("the newest release is chosen first, a beta only when there is nothing else", () => {
  expect(defaultPackVersion([v("3", "beta"), v("2", "release"), v("1", "release")])).toBe("2");
  expect(defaultPackVersion([v("3", "beta")])).toBe("3");
  expect(defaultPackVersion([])).toBe("");
});

test("each catalogue has its name, its pages and what to know before an install", () => {
  const hit = { project_id: "100", slug: "ftb-stoneblock-3" };
  expect(packPage("ftb", hit)).toBe("https://www.feed-the-beast.com/modpacks/100-ftb-stoneblock-3");
  expect(packPage("curseforge", { project_id: "all-the-mods-10", slug: "all-the-mods-10" })).toBe("https://www.curseforge.com/minecraft/modpacks/all-the-mods-10");
  expect(packPage("modrinth", { project_id: "AANobbMI", slug: "sodium" })).toBe("https://modrinth.com/project/AANobbMI");
  expect(catalogueLabel("ftb")).toBe("FTB");
  expect(catalogueLabel("other")).toBe("other");
  expect(catalogueNote("modrinth")).toBeNull();
  expect(catalogueNote("curseforge")).toContain("a panel you linked");
});
