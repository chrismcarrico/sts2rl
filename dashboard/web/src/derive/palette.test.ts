import { describe, expect, it } from "vitest";
import { paletteItems, search } from "./palette";
import { keyLabel, matches } from "../keys";

const runs = [
  { run_id: 12, seed: "FIX12", characters: ["Ironclad"], outcome: "victory", floor: 49 },
  { run_id: 120, seed: "FIX120", characters: ["Silent"], outcome: "defeat", floor: 7 },
  { run_id: 3, seed: "ABC", characters: ["Defect"], outcome: "defeat", floor: 12 },
];

describe("palette", () => {
  const items = paletteItems(["sample", "coop"], "sample", runs);
  it("lists batches, stats views and runs", () => {
    expect(items.filter((i) => i.hint === "batch").map((i) => i.label)).toEqual(["sample", "coop"]);
    expect(items.some((i) => i.to === "/b/sample/stats/cards")).toBe(true);
    expect(items.some((i) => i.to === "/b/sample/r/120")).toBe(true);
  });
  it("puts an exact run number first", () => {
    expect(search(items, "12")[0].to).toBe("/b/sample/r/12");
  });
  it("finds runs by seed and character", () => {
    expect(search(items, "abc").map((i) => i.to)).toEqual(["/b/sample/r/3"]);
    expect(search(items, "silent defeat").map((i) => i.to)).toEqual(["/b/sample/r/120"]);
  });
  it("finds batches and views", () => {
    expect(search(items, "coop")[0].to).toBe("/b/coop");
    expect(search(items, "relics")[0].to).toBe("/b/sample/stats/relics");
  });
});

describe("keys", () => {
  const ev = (key: string, mods: Partial<Record<"shiftKey" | "ctrlKey" | "metaKey" | "altKey", boolean>> = {}) => ({ key, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false, ...mods });
  it("matches plain, shifted and modified keys", () => {
    expect(matches(ev("ArrowRight"), "ArrowRight")).toBe(true);
    expect(matches(ev("ArrowRight", { shiftKey: true }), "ArrowRight")).toBe(false);
    expect(matches(ev("ArrowRight", { shiftKey: true }), "Shift+ArrowRight")).toBe(true);
    expect(matches(ev("D", { shiftKey: true }), "d")).toBe(true);
    expect(matches(ev("?", { shiftKey: true }), "?")).toBe(true);
    expect(matches(ev("d", { ctrlKey: true }), "d")).toBe(false);
    expect(matches(ev("k", { ctrlKey: true }), "Mod+k", false)).toBe(true);
    expect(matches(ev("k", { metaKey: true }), "Mod+k", true)).toBe(true);
    expect(matches(ev("k", { ctrlKey: true }), "Mod+k", true)).toBe(false);
  });
  it("labels keys for the help", () => {
    expect(keyLabel("Shift+ArrowLeft", false)).toBe("Shift+←");
    expect(keyLabel("Mod+k", false)).toBe("Ctrl+K");
    expect(keyLabel("Mod+k", true)).toBe("⌘K");
  });
});
