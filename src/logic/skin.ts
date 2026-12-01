import type { SavedSkin, Skin } from "../api";

type Css = Record<string, string>;
export interface Box {
  style: Css;
  faces: Css[];
}
export interface Part {
  swing: string;
  style: Css;
  boxes: Box[];
}

// One box of the player, in skin pixels: where it sits in a figure of 16 by 32, its width, height
// and depth, and where its faces start in the picture (inner layer, outer layer, the old 64 by 32 layout).
const parts = (arm: number) => [
  { at: [4, 0], size: [8, 8, 8], inner: [0, 0], outer: [32, 0], old: [0, 0], swing: "" },
  { at: [4, 8], size: [8, 12, 4], inner: [16, 16], outer: [16, 32], old: [16, 16], swing: "" },
  { at: [4 - arm, 8], size: [arm, 12, 4], inner: [40, 16], outer: [40, 32], old: [40, 16], swing: "sw-a" },
  { at: [12, 8], size: [arm, 12, 4], inner: [32, 48], outer: [48, 48], old: [40, 16], swing: "sw-b" },
  { at: [4, 20], size: [4, 12, 4], inner: [0, 16], outer: [0, 32], old: [0, 16], swing: "sw-b" },
  { at: [8, 20], size: [4, 12, 4], inner: [16, 48], outer: [0, 48], old: [0, 16], swing: "sw-a" },
];

function box([w, h, d]: number[], [u, v]: number[], unit: number, sheet: number, grow: number): Box {
  const px = (n: number) => `${+(n * unit).toFixed(2)}px`;
  const face = (fw: number, fh: number, turn: string, depth: number, tx: number, ty: number): Css => ({
    left: px((w - fw) / 2),
    top: px((h - fh) / 2),
    width: px(fw),
    height: px(fh),
    transform: `${turn} translateZ(${px(depth / 2)})`.trim(),
    backgroundSize: `${px(64)} ${px(sheet)}`,
    backgroundPosition: `${px(-tx)} ${px(-ty)}`,
  });
  return {
    style: { width: px(w), height: px(h), transform: grow ? `scale3d(${(w + grow) / w}, ${(h + grow) / h}, ${(d + grow) / d})` : "" },
    // front, back, the player's right, the player's left, top, bottom
    faces: [
      face(w, h, "", d, u + d, v + d),
      face(w, h, "rotateY(180deg)", d, u + 2 * d + w, v + d),
      face(d, h, "rotateY(-90deg)", w, u, v + d),
      face(d, h, "rotateY(90deg)", w, u + d + w, v + d),
      face(w, d, "rotateX(90deg)", h, u + d, v),
      face(w, d, "rotateX(-90deg)", h, u + d + w, v),
    ],
  };
}

// A cape is a picture of 64 by 32 with one box of 10 by 16 by 1. It hangs from the shoulders behind
// the body and is turned around, as the game does, so the side with the drawing faces backwards.
function cape(unit: number): Part {
  const b = box([10, 16, 1], [0, 0], unit, 32, 0);
  return {
    swing: "sw-cape",
    style: { left: `${3 * unit}px`, top: `${8 * unit}px`, width: `${10 * unit}px`, height: `${16 * unit}px`, translate: `0 0 ${-2.6 * unit}px`, transform: "rotateY(180deg) rotateX(10deg)" },
    boxes: [{ ...b, faces: b.faces.map((f) => ({ ...f, backgroundImage: "var(--cape)" })) }],
  };
}

// `old` is a skin of 64 by 32: the left arm and leg repeat the right ones, and only the head has an outer layer.
// ponytail: the repeated limbs are not mirrored, as the game does; mirror the faces if that shows.
export function figure(slim: boolean, old: boolean, unit: number, caped = false): Part[] {
  const body = parts(slim ? 3 : 4).map((p, i) => ({
    swing: p.swing,
    style: { left: `${p.at[0] * unit}px`, top: `${p.at[1] * unit}px`, width: `${p.size[0] * unit}px`, height: `${p.size[1] * unit}px` },
    boxes: [
      box(p.size, old ? p.old : p.inner, unit, old ? 32 : 64, 0),
      ...(old && i > 0 ? [] : [box(p.size, p.outer, unit, old ? 32 : 64, i === 0 ? 1 : 0.5)]),
    ],
  }));
  return caped ? [...body, cape(unit)] : body;
}

export interface Tile {
  // Empty for the skin at Mojang that is not saved.
  file: string;
  name: string;
  slim: boolean;
  picture: string;
  wearing: boolean;
}

// The saved skins, and before them the skin the player wears when it is none of those.
export function tiles(skins: SavedSkin[], current: Skin | null): Tile[] {
  const worn = current?.url ?? null;
  const saved = skins.map((s) => ({ file: s.file, name: s.name, slim: s.slim, picture: s.picture, wearing: worn !== null && s.texture === worn }));
  if (worn === null || saved.some((t) => t.wearing)) return saved;
  return [{ file: "", name: "Current skin", slim: current!.slim, picture: worn, wearing: true }, ...saved];
}

export function facing(turned: number): { angle: number; text: string } {
  const angle = ((Math.round(turned) % 360) + 360) % 360;
  const side = angle < 45 || angle >= 315 ? "front" : angle < 135 ? "its left side" : angle < 225 ? "back" : "its right side";
  return { angle, text: `Showing ${side}, turned ${angle} degrees` };
}
