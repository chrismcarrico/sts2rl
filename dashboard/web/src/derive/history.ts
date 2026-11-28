import type { Changes, Floor, RunDoc } from "../schema.gen";
import { KIND_LABEL, name, roomName } from "./names";

export type What = "card" | "relic" | "potion";
export type How = "add" | "remove" | "upgrade";

export interface HistoryEntry {
  /** Index into `doc.floors`. */
  floorIndex: number;
  floor: number;
  what: What;
  how: How;
  /** Card key (the new key for an upgrade), relic or potion id. */
  id: string;
  /** What did it: a decision (`Card reward`, `Upgrade`, ...), or `Fight` / `Floor` for anything else on the floor. */
  via: string;
  /** Where: the floor's event, or its room. */
  where: string;
}

export interface History {
  startDeck: string[];
  startRelics: string[];
  entries: HistoryEntry[];
}

const LISTS: [keyof Changes, What, How][] = [
  ["cards_added", "card", "add"],
  ["cards_removed", "card", "remove"],
  ["cards_upgraded", "card", "upgrade"],
  ["relics_added", "relic", "add"],
  ["relics_removed", "relic", "remove"],
  ["potions_added", "potion", "add"],
  ["potions_removed", "potion", "remove"],
];

function seatChanges(cs: Changes[] | undefined, seat: number): Changes | undefined {
  return cs?.find((c) => c.seat === seat);
}

/** Every deck, relic and potion change of player `seat`, in order, with what caused it. */
export function history(doc: RunDoc, seat: number): History {
  const entries: HistoryEntry[] = [];
  doc.floors.forEach((f: Floor, floorIndex) => {
    // What the floor's decisions explain; the rest of the floor's changes came from elsewhere.
    const where = f.event ? name(doc.glossary, "event", f.event) : roomName(f.room);
    const left = new Map<string, number>();
    const total = seatChanges(f.changes, seat);
    for (const [key] of LISTS) for (const id of (total?.[key] as string[] | undefined) ?? []) left.set(`${key}\u0000${id}`, (left.get(`${key}\u0000${id}`) ?? 0) + 1);
    for (const it of f.items) {
      if (it.type !== "decision") continue;
      const c = seatChanges(it.changes, seat);
      if (!c) continue;
      for (const [key, what, how] of LISTS) {
        for (const id of (c[key] as string[] | undefined) ?? []) {
          entries.push({ floorIndex, floor: f.floor, what, how, id, via: KIND_LABEL[it.kind] ?? it.title, where });
          const k = `${key}\u0000${id}`;
          left.set(k, (left.get(k) ?? 0) - 1);
        }
      }
    }
    const via = f.items.some((it) => it.type === "combat") ? "Fight" : "Floor";
    for (const [k, n] of left) {
      const [key, id] = k.split("\u0000");
      const [, what, how] = LISTS.find(([x]) => x === key)!;
      for (let j = 0; j < n; j++) entries.push({ floorIndex, floor: f.floor, what, how, id, via, where });
    }
  });
  const first = doc.floors[0]?.enter[seat];
  return { startDeck: first?.deck ?? [], startRelics: first?.relics ?? [], entries };
}

/** The key a card had before its last upgrade: `Bash+` -> `Bash`, `X+3` -> `X+2`, `X+2` -> `X+`. */
export function previousKey(key: string): string {
  const m = key.match(/^(.*)\+(\d*)$/);
  if (!m) return key;
  const n = m[2] === "" ? 1 : Number(m[2]);
  return n <= 1 ? m[1] : n === 2 ? `${m[1]}+` : `${m[1]}+${n - 1}`;
}

/** The deck after applying `entries` to `startDeck` (as a sorted list). */
export function replayDeck(h: History): string[] {
  const deck = [...h.startDeck];
  const take = (id: string) => {
    const i = deck.indexOf(id);
    if (i >= 0) deck.splice(i, 1);
  };
  for (const e of h.entries) {
    if (e.what !== "card") continue;
    if (e.how === "add") deck.push(e.id);
    else if (e.how === "remove") take(e.id);
    else {
      take(previousKey(e.id));
      deck.push(e.id);
    }
  }
  return deck.sort();
}
