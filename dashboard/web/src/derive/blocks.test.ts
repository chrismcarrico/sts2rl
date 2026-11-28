import { readFileSync, readdirSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { RunDoc } from "../schema.gen";
import { type Block, groupItems, mergeChanges } from "./blocks";

const FIXTURES = join(__dirname, "../../../server/tests/fixtures");

function docs(): RunDoc[] {
  const out: RunDoc[] = [];
  const dirs = [join(FIXTURES, "sample", "runs"), join(FIXTURES, "coop", "runs")];
  for (const dir of dirs) for (const f of readdirSync(dir)) out.push(JSON.parse(gunzipSync(readFileSync(join(dir, f))).toString()));
  return out;
}

const size = (b: Block) => (b.kind === "rewards" || b.kind === "shop" ? b.items.length : 1);

describe("groupItems", () => {
  it("puts every item in exactly one block", () => {
    for (const d of docs()) {
      for (const f of d.floors) {
        const blocks = groupItems(f.items);
        expect(blocks.reduce((s, b) => s + size(b), 0)).toBe(f.items.length);
        expect(blocks.every((b) => b !== undefined && !(b.kind === "step" && !b.s))).toBe(true);
      }
    }
  });

  it("links a card reward to the card picked from it", () => {
    let linked = 0;
    for (const d of docs())
      for (const f of d.floors)
        for (const b of groupItems(f.items))
          if (b.kind === "rewards")
            for (const t of b.taken)
              if (t.option.kind === "card_reward" && t.card) {
                linked++;
                expect(t.card.others.length + (t.card.picked ? 1 : 0)).toBeGreaterThan(0);
              }
    expect(linked).toBeGreaterThan(0);
  });

  it("sums a shop visit's prices", () => {
    for (const d of docs())
      for (const f of d.floors)
        for (const b of groupItems(f.items))
          if (b.kind === "shop") {
            expect(b.spent).toBe(b.bought.reduce((s, x) => s + (x.option.cost ?? 0), 0));
            const gold = b.changes.find((c) => c.seat === b.player)?.gold ?? 0;
            expect(gold).toBeLessThanOrEqual(0);
          }
  });
});

it("merges changes per seat", () => {
  const m = mergeChanges([
    [{ seat: 0, hp: -3, max_hp: 0, gold: 5, cards_added: ["A"] }],
    [
      { seat: 0, hp: 1, max_hp: 0, gold: 0, cards_added: ["B"] },
      { seat: 1, hp: 0, max_hp: 0, gold: 2 },
    ],
  ]);
  expect(m).toEqual([
    { seat: 0, hp: -2, max_hp: 0, gold: 5, cards_added: ["A", "B"] },
    { seat: 1, hp: 0, max_hp: 0, gold: 2 },
  ]);
});
