import { expect, test } from "vitest";
import type { WorldCopy } from "../api";
import { copyLabel, restoreBody, sizeText, whenText } from "./worlds";

const copy = (extra: Partial<WorldCopy> = {}): WorldCopy => ({ id: "by-hand/1/Home", world: "Home", pack: null, bytes: 1, made_at: 0, ...extra });

test("sizes and times", () => {
  expect(sizeText(0)).toBe("0.0 MB");
  expect(sizeText(10)).toBe("0.1 MB");
  expect(sizeText(5 * 1048576)).toBe("5.0 MB");
  expect(sizeText(1536 * 1048576)).toBe("1.5 GB");
  expect(whenText(0)).toBe("—");
  expect(whenText(new Date(2026, 11, 3, 9, 5).getTime() / 1000)).toBe("3 December 2026, 09:05");
});

test("a copy says where it came from and what a restore does", () => {
  expect(copyLabel(copy())).toBe("Made by hand");
  expect(copyLabel(copy({ pack: "1.3.7" }))).toBe("Before pack version 1.3.7 was replaced");
  expect(restoreBody(copy(), [{ name: "Home" }])).toContain("kept as a copy of its own");
  expect(restoreBody(copy(), [{ name: "Other" }])).toBe("The copy of — is put back as Home.");
});
