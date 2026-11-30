import { readFileSync, readdirSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { join } from "node:path";
import { expect, it } from "vitest";
import type { RunDoc } from "../schema.gen";
import { copyHistory } from "./copies";

const dir = join(__dirname, "../../../server/tests/fixtures/sample/runs");
const docs = (): RunDoc[] => readdirSync(dir).map((f) => JSON.parse(gunzipSync(readFileSync(join(dir, f))).toString()));

it("follows a copy from its start to the end of the run", () => {
  for (const d of docs()) {
    const end = d.summary.players[0].deck;
    for (const c of end) {
      const h = copyHistory(d, 0, c.copy);
      expect(h.length).toBeGreaterThan(0);
      expect(["start", "add"]).toContain(h[0].how);
      expect(h.some((e) => e.how === "remove")).toBe(false);
      // The last change leaves it as it ends.
      const changes = h.filter((e) => e.how !== "played");
      expect(changes[changes.length - 1].key).toBe(c.key);
    }
  }
});

it("counts the plays of a copy", () => {
  const d = docs().find((x) => x.summary.outcome === "victory")!;
  const plays = (copy: number) => copyHistory(d, 0, copy).reduce((n, e) => n + (e.how === "played" ? e.count! : 0), 0);
  const total = d.summary.players[0].deck.reduce((n, c) => n + plays(c.copy), 0);
  expect(total).toBeGreaterThan(0);
});
