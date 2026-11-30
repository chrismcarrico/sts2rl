import type { DeckCard, RunDoc } from "../schema.gen";

export interface CopyEvent {
  /** Index into `doc.floors`. */
  floorIndex: number;
  floor: number;
  how: "start" | "add" | "upgrade" | "mods" | "remove" | "played";
  /** The card's key after the event (`played`: the key it was played as). */
  key: string;
  /** Its enchantments and afflictions after the event. */
  mods: string[];
  /** `played`: how many times in that floor's fights. */
  count?: number;
}

const sameMods = (a: string[] | undefined, b: string[] | undefined) => (a ?? []).join("|") === (b ?? []).join("|");

/** What happened to one copy of a card (`DeckCard.copy`) over the run, floor by floor. */
export function copyHistory(doc: RunDoc, seat: number, copy: number): CopyEvent[] {
  const out: CopyEvent[] = [];
  let last: DeckCard | undefined;
  doc.floors.forEach((f, floorIndex) => {
    const at = (list: typeof f.enter) => list.find((p) => p.seat === seat)?.deck.find((c) => c.copy === copy);
    const push = (how: CopyEvent["how"], c: DeckCard, count?: number) =>
      out.push({ floorIndex, floor: f.floor, how, key: c.key, mods: c.mods ?? [], ...(count !== undefined ? { count } : {}) });
    const enter = at(f.enter);
    if (floorIndex === 0 && enter) push("start", enter);
    last = enter ?? last;
    let plays = 0;
    let playedAs: string | undefined;
    for (const it of f.items)
      if (it.type === "combat")
        for (const a of it.actions)
          if (a.player === seat && a.kind === "play" && a.copy === copy) {
            plays++;
            playedAs = a.card ?? playedAs;
          }
    if (plays > 0) out.push({ floorIndex, floor: f.floor, how: "played", key: playedAs ?? last?.key ?? "?", mods: last?.mods ?? [], count: plays });
    const exit = at(f.exit);
    if (exit && !enter) push("add", exit);
    else if (!exit && enter) push("remove", enter);
    else if (exit && enter) {
      if (exit.key !== enter.key) push("upgrade", exit);
      if (!sameMods(exit.mods, enter.mods)) push("mods", exit);
    }
    last = exit ?? last;
  });
  return out;
}
