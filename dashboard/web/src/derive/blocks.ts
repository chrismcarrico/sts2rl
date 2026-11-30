import type { Changes, Combat, Decision, Item, OptionInfo, Step } from "../schema.gen";

/** Something taken from a rewards screen; a card reward carries the card pick it opened. */
export interface Taken {
  option: OptionInfo;
  /** For a card reward: the pick (or `null` if skipped) and the cards passed over. */
  card?: { picked: OptionInfo | null; others: OptionInfo[] };
}

export interface Bought {
  option: OptionInfo;
  /** For the card removal service: the card removed. */
  removed?: OptionInfo;
}

/**
 * A floor's items, grouped for reading: a rewards screen (all its picks, the card reward it
 * opened, what was left) and a shop visit (what was bought, what was left) are one block each,
 * and a map choice is a one-line block.
 */
export type Block =
  | { kind: "map"; d: Decision }
  | { kind: "rewards"; player: number; taken: Taken[]; left: OptionInfo[]; changes: Changes[]; items: Item[] }
  | { kind: "shop"; player: number; bought: Bought[]; left: OptionInfo[]; spent: number; changes: Changes[]; items: Item[] }
  | { kind: "decision"; d: Decision }
  | { kind: "combat"; c: Combat }
  | { kind: "step"; s: Step };

const LIST_KEYS = ["cards_added", "cards_removed", "cards_upgraded", "cards_modded", "relics_added", "relics_removed", "potions_added", "potions_removed"] as const;

/** The per-seat sum of several decisions' changes. */
export function mergeChanges(all: Changes[][]): Changes[] {
  const by = new Map<number, Changes>();
  for (const cs of all) {
    for (const c of cs) {
      const m = by.get(c.seat) ?? { seat: c.seat, hp: 0, max_hp: 0, gold: 0 };
      m.hp = (m.hp ?? 0) + (c.hp ?? 0);
      m.max_hp = (m.max_hp ?? 0) + (c.max_hp ?? 0);
      m.gold = (m.gold ?? 0) + (c.gold ?? 0);
      for (const k of LIST_KEYS) if (c[k]?.length) m[k] = [...(m[k] ?? []), ...c[k]!];
      by.set(c.seat, m);
    }
  }
  return [...by.values()].sort((a, b) => a.seat - b.seat);
}

type Open =
  | { kind: "rewards"; player: number; decisions: Decision[]; taken: Taken[]; left: OptionInfo[]; items: Item[] }
  | { kind: "shop"; player: number; decisions: Decision[]; bought: Bought[]; left: OptionInfo[]; items: Item[]; pendingRemoval: boolean };

const picks = (d: Decision) => d.picked.map((i) => d.options[i]).filter(Boolean);

export function groupItems(items: Item[]): Block[] {
  const out: Block[] = [];
  // At most one open group per player (co-op players visit rewards and shops side by side).
  const open = new Map<number, { at: number; g: Open }>();
  const close = (player: number) => {
    const o = open.get(player);
    if (!o) return;
    open.delete(player);
    const g = o.g;
    const changes = mergeChanges(g.decisions.map((d) => d.changes));
    out[o.at] =
      g.kind === "rewards"
        ? { kind: "rewards", player, taken: g.taken, left: g.left, changes, items: g.items }
        : {
            kind: "shop",
            player,
            bought: g.bought,
            left: g.left,
            spent: g.bought.reduce((s, b) => s + (b.option.cost ?? 0), 0),
            changes,
            items: g.items,
          };
  };
  const closeAll = () => [...open.keys()].forEach(close);
  const start = (g: Open) => {
    out.push({ kind: "step", s: undefined as unknown as Step }); // placeholder, filled on close
    open.set(g.player, { at: out.length - 1, g });
  };

  for (const it of items) {
    if (it.type === "combat") {
      closeAll();
      out.push({ kind: "combat", c: it });
      continue;
    }
    if (it.type === "step") {
      // A potion used or discarded on a rewards or shop screen belongs to it.
      const o = open.get(it.player);
      if (o) o.g.items.push(it);
      else out.push({ kind: "step", s: it });
      continue;
    }
    const d = it;
    const o = open.get(d.player)?.g;
    if (d.kind === "Map") {
      close(d.player);
      out.push({ kind: "map", d });
      continue;
    }
    if (d.kind === "Rewards") {
      if (o?.kind !== "rewards") {
        close(d.player);
        start({ kind: "rewards", player: d.player, decisions: [], taken: [], left: [], items: [] });
      }
      const g = open.get(d.player)!.g as Extract<Open, { kind: "rewards" }>;
      g.decisions.push(d);
      g.items.push(d);
      for (const p of picks(d)) g.taken.push({ option: p });
      if (d.skipped) {
        g.left = d.options.filter((x) => !x.disabled);
        close(d.player);
      }
      continue;
    }
    if (d.kind === "CardReward" && o?.kind === "rewards") {
      o.decisions.push(d);
      o.items.push(d);
      const t = [...o.taken].reverse().find((x) => x.option.kind === "card_reward" && !x.card);
      const chosen = picks(d)[0];
      const isCard = chosen && chosen.kind === "card";
      const card = { picked: isCard ? chosen : null, others: d.options.filter((x) => x.kind === "card" && x !== chosen) };
      if (t) t.card = card;
      else o.taken.push({ option: { label: "Card reward", kind: "card_reward" }, card });
      continue;
    }
    if (d.kind === "DiscardPotion" && o) {
      o.decisions.push(d);
      o.items.push(d);
      continue;
    }
    if (d.kind === "Shop") {
      if (o?.kind !== "shop") {
        close(d.player);
        start({ kind: "shop", player: d.player, decisions: [], bought: [], left: [], items: [], pendingRemoval: false });
      }
      const g = open.get(d.player)!.g as Extract<Open, { kind: "shop" }>;
      g.decisions.push(d);
      g.items.push(d);
      for (const p of picks(d)) {
        g.bought.push({ option: p });
        if (p.kind === "shop_removal") g.pendingRemoval = true;
      }
      if (d.skipped) {
        g.left = d.options.filter((x) => !x.disabled || x.kind.startsWith("shop_"));
        close(d.player);
      }
      continue;
    }
    if (d.kind === "DeckForRemoval" && o?.kind === "shop" && o.pendingRemoval) {
      o.decisions.push(d);
      o.items.push(d);
      o.pendingRemoval = false;
      const b = [...o.bought].reverse().find((x) => x.option.kind === "shop_removal" && !x.removed);
      if (b) b.removed = picks(d)[0];
      continue;
    }
    close(d.player);
    out.push({ kind: "decision", d });
  }
  closeAll();
  return out;
}
