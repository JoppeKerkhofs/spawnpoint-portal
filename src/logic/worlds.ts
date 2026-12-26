import type { WorldCopy } from "../api";
import { clock } from "./format";

export function sizeText(bytes: number): string {
  const mb = bytes / 1048576;
  return mb >= 1024 ? `${(mb / 1024).toFixed(1)} GB` : `${bytes > 0 && mb < 0.05 ? "0.1" : mb.toFixed(1)} MB`;
}

export function whenText(secs: number): string {
  if (!secs) return "—";
  const d = new Date(secs * 1000);
  return `${d.getDate()} ${d.toLocaleString("en-GB", { month: "long" })} ${d.getFullYear()}, ${clock(d)}`;
}

export const copyLabel = (c: WorldCopy): string => (c.pack ? `Before pack version ${c.pack} was replaced` : "Made by hand");

// What a restore does to the world that is there now, said before it happens.
export const restoreBody = (c: WorldCopy, worlds: { name: string }[]): string =>
  worlds.some((w) => w.name === c.world)
    ? `The copy of ${whenText(c.made_at)} takes the place of ${c.world}. The world as it is now is kept as a copy of its own, so you can go back.`
    : `The copy of ${whenText(c.made_at)} is put back as ${c.world}.`;
