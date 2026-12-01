import { expect, test } from "vitest";
import { facing, figure, tiles } from "./skin";

test("the faces are cut from the right places of the skin", () => {
  const [head, , rightArm, leftArm] = figure(false, false, 1);
  expect(head.boxes[0].faces.map((f) => f.backgroundPosition)).toEqual(["-8px -8px", "-24px -8px", "0px -8px", "-16px -8px", "-8px 0px", "-16px 0px"]);
  expect(head.boxes[1].faces[0].backgroundPosition).toBe("-40px -8px");
  expect(rightArm.style.left).toBe("0px");
  expect(rightArm.boxes[0].faces[0]).toMatchObject({ width: "4px", height: "12px", backgroundPosition: "-44px -20px", transform: "translateZ(2px)" });
  expect(leftArm.boxes[0].faces[0].backgroundPosition).toBe("-36px -52px");

  const slim = figure(true, false, 9)[2];
  expect(slim.style.left).toBe("9px");
  expect(slim.boxes[0].faces[0]).toMatchObject({ width: "27px", backgroundSize: "576px 576px" });
  expect(slim.boxes[0].faces[1].backgroundPosition).toBe("-459px -180px");
});

test("an old skin of 64 by 32 has one arm and leg, and a hat only", () => {
  const old = figure(false, true, 1);
  expect(old.map((p) => p.boxes.length)).toEqual([2, 1, 1, 1, 1, 1]);
  expect(old[3].boxes[0].faces[0]).toMatchObject({ backgroundPosition: "-44px -20px", backgroundSize: "64px 32px" });
  expect(old[5].boxes[0].faces[0].backgroundPosition).toBe("-4px -20px");
});

test("a cape hangs behind the body with its drawing outwards", () => {
  expect(figure(false, false, 1)).toHaveLength(6);
  const cape = figure(false, false, 2, true)[6];
  expect(cape.style).toMatchObject({ left: "6px", top: "16px", width: "20px", translate: "0 0 -5.2px", transform: "rotateY(180deg) rotateX(10deg)" });
  expect(cape.boxes[0].faces[0]).toMatchObject({ width: "20px", height: "32px", backgroundPosition: "-2px -2px", backgroundSize: "128px 64px", backgroundImage: "var(--cape)" });
  expect(cape.boxes[0].faces[1].backgroundPosition).toBe("-24px -2px");
});

test("the skin at Mojang is a tile of its own until it is saved", () => {
  const saved = [
    { file: "a.png", name: "A", slim: false, texture: null, picture: "data:a" },
    { file: "b.png", name: "B", slim: true, texture: "https://textures.minecraft.net/texture/b", picture: "data:b" },
  ];
  expect(tiles(saved, null).map((t) => t.wearing)).toEqual([false, false]);
  expect(tiles(saved, { url: null, slim: false, capes: [] })).toHaveLength(2);
  expect(tiles(saved, { url: "https://textures.minecraft.net/texture/b", slim: true, capes: [] }).map((t) => t.wearing)).toEqual([false, true]);
  const other = tiles(saved, { url: "https://textures.minecraft.net/texture/c", slim: true, capes: [] });
  expect(other[0]).toEqual({ file: "", name: "Current skin", slim: true, picture: "https://textures.minecraft.net/texture/c", wearing: true });
  expect(other).toHaveLength(3);
});

test("the turn of the figure is said in words", () => {
  expect(facing(-30)).toEqual({ angle: 330, text: "Showing front, turned 330 degrees" });
  expect(facing(180).text).toContain("back");
});
