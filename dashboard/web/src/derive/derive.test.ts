import { readFileSync, readdirSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { RunDoc } from "../schema.gen";
import { history, previousKey, replayDeck } from "./history";
import { timeline } from "./timeline";
import { humanize } from "./names";

const FIXTURES = join(__dirname, "../../../server/tests/fixtures");

function docs(): RunDoc[] {
  const out: RunDoc[] = [];
  for (const b of ["sample", "coop"]) {
    const dir = join(FIXTURES, b, "runs");
    for (const f of readdirSync(dir)) out.push(JSON.parse(gunzipSync(readFileSync(join(dir, f))).toString()));
  }
  return out;
}

describe("timeline", () => {
  it("has one point per floor that matches the floor's exit", () => {
    for (const d of docs()) {
      for (let seat = 0; seat < d.characters.length; seat++) {
        const t = timeline(d, seat);
        expect(t.length).toBe(d.floors.length);
        t.forEach((p, i) => {
          expect(p.hp).toBe(d.floors[i].exit[seat].hp);
          expect(p.deck).toBe(d.floors[i].exit[seat].deck.length);
        });
        const last = t[t.length - 1];
        expect(last.hp).toBe(d.summary.players[seat].hp);
      }
    }
  });
});

describe("history", () => {
  it("replays to the final deck", () => {
    for (const d of docs()) {
      for (let seat = 0; seat < d.characters.length; seat++) {
        const h = history(d, seat);
        expect(replayDeck(h)).toEqual(d.summary.players[seat].deck.map((c) => c.key).sort());
      }
    }
  });
  it("credits card rewards to the decision", () => {
    const d = docs().find((x) => x.summary.outcome === "victory")!;
    const h = history(d, 0);
    expect(h.entries.some((e) => e.what === "card" && e.how === "add" && e.via === "Card reward")).toBe(true);
  });
  it("knows upgrade keys", () => {
    expect(previousKey("Bash+")).toBe("Bash");
    expect(previousKey("SearingBlow+2")).toBe("SearingBlow+");
    expect(previousKey("SearingBlow+3")).toBe("SearingBlow+2");
  });
});

it("humanizes ids", () => {
  expect(humanize("JawWorm")).toBe("Jaw Worm");
  expect(humanize("TheInsatiableBoss")).toBe("The Insatiable Boss");
});

it("does not double-count a card added and upgraded on the same floor", () => {
  const p = (deck: string[]) => ({ seat: 0, hp: 1, max_hp: 1, gold: 0, deck: deck.map((key, copy) => ({ key, copy })), relics: [], potions: [] });
  const dec = (kind: string, changes: object) => ({ type: "decision", kind, title: kind, player: 0, changes: [{ seat: 0, hp: 0, max_hp: 0, gold: 0, ...changes }] });
  const doc = {
    glossary: { events: {} },
    floors: [
      {
        floor: 1,
        room: "Elite",
        enter: [p(["Strike"])],
        exit: [p(["BattleTrance+", "Strike"])],
        // The floor's net change is "added BattleTrance+"; the decisions say how.
        changes: [{ seat: 0, hp: 0, max_hp: 0, gold: 0, cards_added: ["BattleTrance+"] }],
        items: [dec("CardReward", { cards_added: ["BattleTrance"] }), dec("Rewards", { cards_upgraded: ["BattleTrance+"] })],
      },
    ],
  } as unknown as RunDoc;
  const h = history(doc, 0);
  expect(h.entries.map((e) => `${e.how} ${e.id} ${e.via}`)).toEqual(["add BattleTrance Card reward", "upgrade BattleTrance+ Rewards"]);
  expect(replayDeck(h)).toEqual(["BattleTrance+", "Strike"]);
});

describe("damage taken per floor", () => {
  it("sums the floor's fights for the seat", () => {
    for (const d of docs()) {
      for (let seat = 0; seat < d.characters.length; seat++) {
        const t = timeline(d, seat).reduce((s, p) => s + p.taken, 0);
        expect(t).toBe(d.summary.players[seat].damage_taken);
      }
    }
  });
});
