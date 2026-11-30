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

/** Multiset difference: (in `b` but not `a`, in `a` but not `b`). */
function diff(a: string[], b: string[]): [string[], string[]] {
  const n = new Map<string, number>();
  for (const x of a) n.set(x, (n.get(x) ?? 0) - 1);
  for (const x of b) n.set(x, (n.get(x) ?? 0) + 1);
  const added: string[] = [];
  const removed: string[] = [];
  for (const [k, v] of [...n.entries()].sort()) {
    for (let i = 0; i < v; i++) added.push(k);
    for (let i = 0; i < -v; i++) removed.push(k);
  }
  return [added, removed];
}

const base = (k: string) => k.replace(/\+\d*$/, "");

/** Applies one decision's changes for a player to the running deck, relics and potions. */
function apply(state: { deck: string[]; relics: string[]; potions: string[] }, c: Changes) {
  const take = (list: string[], id: string) => {
    const i = list.indexOf(id);
    if (i >= 0) list.splice(i, 1);
  };
  for (const id of c.cards_added ?? []) state.deck.push(id);
  for (const id of c.cards_removed ?? []) take(state.deck, id);
  for (const id of c.cards_upgraded ?? []) {
    take(state.deck, previousKey(id));
    state.deck.push(id);
  }
  for (const id of c.relics_added ?? []) state.relics.push(id);
  for (const id of c.relics_removed ?? []) take(state.relics, id);
  for (const id of c.potions_added ?? []) state.potions.push(id);
  for (const id of c.potions_removed ?? []) take(state.potions, id);
}

/**
 * Every deck, relic and potion change of player `seat`, in order, with what caused it. Each
 * decision's changes are credited to it; whatever else changed on the floor (the arriving state
 * plus the decisions' changes, against the leaving state) is credited to the fight or the floor.
 */
export function history(doc: RunDoc, seat: number): History {
  const entries: HistoryEntry[] = [];
  doc.floors.forEach((f: Floor, floorIndex) => {
    const where = f.event ? name(doc.glossary, "event", f.event) : roomName(f.room);
    const enter = f.enter.find((p) => p.seat === seat);
    const exit = f.exit.find((p) => p.seat === seat);
    if (!enter || !exit) return;
    const state = { deck: enter.deck.map((c) => c.key), relics: enter.relics.map((r) => r.key), potions: enter.potions.filter((p): p is string => !!p) };
    for (const it of f.items) {
      if (it.type !== "decision") continue;
      const c = seatChanges(it.changes, seat);
      if (!c) continue;
      for (const [key, what, how] of LISTS) {
        for (const id of (c[key] as string[] | undefined) ?? []) entries.push({ floorIndex, floor: f.floor, what, how, id, via: KIND_LABEL[it.kind] ?? it.title, where });
      }
      apply(state, c);
    }
    // What the decisions do not explain.
    const via = f.items.some((it) => it.type === "combat") ? "Fight" : "Floor";
    const push = (what: What, how: How, id: string) => entries.push({ floorIndex, floor: f.floor, what, how, id, via, where });
    const [cardsIn, cardsOut] = diff(state.deck, exit.deck.map((c) => c.key));
    // `X` out and `X+` in is an upgrade.
    for (const id of cardsIn) {
      const j = cardsOut.findIndex((o) => base(o) === base(id) && o.length < id.length);
      if (j >= 0) {
        cardsOut.splice(j, 1);
        push("card", "upgrade", id);
      } else push("card", "add", id);
    }
    for (const id of cardsOut) push("card", "remove", id);
    const [relicsIn, relicsOut] = diff(state.relics, exit.relics.map((r) => r.key));
    relicsIn.forEach((id) => push("relic", "add", id));
    relicsOut.forEach((id) => push("relic", "remove", id));
    const [potIn, potOut] = diff(state.potions, exit.potions.filter((p): p is string => !!p));
    potIn.forEach((id) => push("potion", "add", id));
    potOut.forEach((id) => push("potion", "remove", id));
  });
  const first = doc.floors[0]?.enter[seat];
  return { startDeck: first?.deck.map((c) => c.key) ?? [], startRelics: first?.relics.map((r) => r.key) ?? [], entries };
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
