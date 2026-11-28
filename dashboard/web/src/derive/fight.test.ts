import { readFileSync, readdirSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { RunDoc } from "../schema.gen";
import { actionLabel, allCombats, codeLabel, creatureNames, describeEvents, findCombat, fightSeries, pilesAt } from "./fight";

const FIXTURES = join(__dirname, "../../../server/tests/fixtures");

function docs(): RunDoc[] {
  const out: RunDoc[] = [];
  for (const b of ["sample", "coop"]) {
    const dir = join(FIXTURES, b, "runs");
    for (const f of readdirSync(dir)) out.push(JSON.parse(gunzipSync(readFileSync(join(dir, f))).toString()));
  }
  return out;
}

const BAD = /undefined|NaN|\[object|#\d/;

describe("fight text", () => {
  it("labels every action and legal alternative in words", () => {
    for (const d of docs()) {
      for (const { combat } of allCombats(d)) {
        const names = creatureNames(d, combat);
        for (const a of combat.actions) {
          expect(actionLabel(a, d.glossary, names)).not.toMatch(BAD);
          for (const code of a.legal) expect(codeLabel(code, a, d.glossary, names)).not.toMatch(BAD);
        }
      }
    }
  });

  it("names every creature an event mentions", () => {
    for (const d of docs()) {
      for (const { combat } of allCombats(d)) {
        const names = creatureNames(d, combat);
        const evs = combat.start_events.concat(combat.actions.flatMap((a) => a.events));
        for (const e of evs) {
          for (const k of ["tgt", "cid", "src"] as const) {
            const v = (e as Record<string, unknown>)[k];
            if (typeof v === "number") expect(names.has(v), `${e.t}.${k}=${v}`).toBe(true);
          }
        }
        for (const s of describeEvents(evs, d.glossary, names)) for (const l of s.lines) expect(l.text).not.toMatch(BAD);
      }
    }
  });

  it("puts the enemy turn in its own section", () => {
    const d = docs()[0];
    const { combat } = allCombats(d)[0];
    const names = creatureNames(d, combat);
    const end = combat.actions.find((a) => a.kind === "end_turn")!;
    const titles = describeEvents(end.events, d.glossary, names).map((s) => s.title);
    expect(titles).toContain("Enemy turn");
  });

  it("finds fights, HP series and the latest pile contents", () => {
    const d = docs()[0];
    const all = allCombats(d);
    expect(findCombat(d, all[all.length - 1].combat.idx)?.combat).toBe(all[all.length - 1].combat);
    const c = all[0].combat;
    expect(fightSeries(c, 0)).toHaveLength(c.actions.length);
    expect(pilesAt(c, c.actions.length - 1, 0)).not.toBeNull();
  });
});

describe("action deltas", () => {
  it("are the next board minus this one", async () => {
    const { actionDeltas } = await import("./fight");
    for (const d of docs()) {
      for (const { combat } of allCombats(d)) {
        for (let i = 0; i + 1 < combat.actions.length; i++) {
          const ds = actionDeltas(combat, i);
          for (const p of combat.actions[i].state.players) {
            const next = combat.actions[i + 1].state.players.find((q) => q.seat === p.seat)!;
            expect(ds.get(p.seat)!.hp).toBe(next.hp - p.hp);
          }
        }
        // The last action falls back to its events; a fight that was won killed someone in it.
        const last = actionDeltas(combat, combat.actions.length - 1);
        if (combat.result === "win") expect([...last.values()].some((x) => x.died)).toBe(true);
      }
    }
  });
});
