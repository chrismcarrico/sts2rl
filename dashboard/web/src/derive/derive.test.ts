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
        expect(replayDeck(h)).toEqual([...d.summary.players[seat].deck].sort());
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
