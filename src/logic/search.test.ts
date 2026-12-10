import { expect, test } from "vitest";
import { addPage } from "./search";

const hit = (project_id: string) => ({ project_id });

test("a next page adds only what the list does not have yet", () => {
  expect(addPage([], [hit("a"), hit("b")], true)).toEqual({ hits: [hit("a"), hit("b")], more: true });
  expect(addPage([hit("a"), hit("b")], [hit("b"), hit("c")], true)).toEqual({ hits: [hit("a"), hit("b"), hit("c")], more: true });
  expect(addPage([hit("a")], [hit("b")], false).more).toBe(false);
});

test("a catalogue that sends its first page again has no more", () => {
  expect(addPage([hit("a"), hit("b")], [hit("a"), hit("b")], true)).toEqual({ hits: [hit("a"), hit("b")], more: false });
});
