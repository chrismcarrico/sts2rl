import { readFileSync, readdirSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { join } from "node:path";
import { expect, it } from "vitest";
import type { RunDoc } from "../schema.gen";
import { hasPolicy, indexPolicy, probOf, valueOf } from "./policy";

const dir = join(__dirname, "../../../server/tests/fixtures");
const load = (b: string): RunDoc[] => readdirSync(join(dir, b, "runs")).map((f) => JSON.parse(gunzipSync(readFileSync(join(dir, b, "runs", f))).toString()));

it("knows which runs carry an agent's view", () => {
  expect(load("agent").every(hasPolicy)).toBe(true);
  expect(load("sample").some(hasPolicy)).toBe(false);
});

it("gives each option of an agent's decision its probability", () => {
  let checked = 0;
  for (const d of load("agent")) {
    indexPolicy(d);
    for (const f of d.floors)
      for (const item of f.items) {
        if (item.type !== "decision" || !item.steps.some((s) => s.policy)) continue;
        const ps = item.options.map(probOf).filter((p): p is number => p !== undefined);
        expect(ps.length).toBeGreaterThan(0);
        expect(ps.reduce((a, b) => a + b, 0)).toBeLessThanOrEqual(1 + 1e-6);
        expect(valueOf(item) === undefined || typeof valueOf(item) === "number").toBe(true);
        checked++;
      }
  }
  // The uniform agent's fights may end without a decision; then the fight actions carry it.
  for (const d of load("agent"))
    for (const f of d.floors)
      for (const item of f.items)
        if (item.type === "combat")
          for (const a of item.actions)
            if (a.policy?.probs) {
              expect(a.policy.probs.length).toBe(a.legal.length);
              checked++;
            }
  expect(checked).toBeGreaterThan(0);
});

it("has every co-op player's view on its own fight actions", () => {
  const docs = load("coopagent");
  expect(docs.every(hasPolicy)).toBe(true);
  const seats = new Set<number>();
  for (const d of docs)
    for (const f of d.floors)
      for (const item of f.items)
        if (item.type === "combat")
          for (const a of item.actions)
            if (a.policy?.probs) {
              expect(a.policy.probs.length).toBe(a.legal.length);
              seats.add(a.player);
            }
  expect([...seats].sort()).toEqual([0, 1]);
});
