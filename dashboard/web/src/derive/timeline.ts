import type { Floor, RunDoc } from "../schema.gen";

export interface FloorPoint {
  /** Index into `doc.floors`. */
  i: number;
  floor: number;
  act: number;
  room: string;
  /** On leaving the floor. */
  hp: number;
  maxHp: number;
  gold: number;
  deck: number;
  /** On arriving. */
  enter: { hp: number; maxHp: number; gold: number; deck: number };
  fight?: "win" | "loss" | "unfinished";
}

export function fightResult(f: Floor): FloorPoint["fight"] {
  for (const it of f.items) if (it.type === "combat") return it.result as FloorPoint["fight"];
  return undefined;
}

/** One point per floor for player `seat`. */
export function timeline(doc: RunDoc, seat: number): FloorPoint[] {
  return doc.floors.map((f, i) => {
    const x = f.exit[seat] ?? f.enter[seat];
    const e = f.enter[seat];
    return {
      i,
      floor: f.floor,
      act: f.act,
      room: f.room,
      hp: x.hp,
      maxHp: x.max_hp,
      gold: x.gold,
      deck: x.deck.length,
      enter: { hp: e.hp, maxHp: e.max_hp, gold: e.gold, deck: e.deck.length },
      fight: fightResult(f),
    };
  });
}
