import type { Combat, CombatAction, Event, Glossary, IntentState, RelicState, RunDoc } from "../schema.gen";
import { name } from "./names";

/** The fight with index `idx` and the floor it is on. */
export function findCombat(doc: RunDoc, idx: number): { combat: Combat; floorIndex: number } | null {
  for (let fi = 0; fi < doc.floors.length; fi++) {
    for (const it of doc.floors[fi].items) {
      if (it.type === "combat" && it.idx === idx) return { combat: it, floorIndex: fi };
    }
  }
  return null;
}

/** Every fight of the run, in order. */
export function allCombats(doc: RunDoc): { combat: Combat; floorIndex: number }[] {
  const out: { combat: Combat; floorIndex: number }[] = [];
  doc.floors.forEach((f, fi) => f.items.forEach((it) => it.type === "combat" && out.push({ combat: it, floorIndex: fi })));
  return out;
}

/** Display names of the fight's creatures by combat id; repeated monsters are numbered. */
export function creatureNames(doc: RunDoc, c: Combat): Map<number, string> {
  const g = doc.glossary;
  const out = new Map<number, string>();
  const coop = doc.characters.length > 1;
  const seen = new Map<string, number>();
  const total = new Map<string, number>();
  for (const cr of c.creatures) if (cr.kind === "monster" && cr.monster) total.set(cr.monster, (total.get(cr.monster) ?? 0) + 1);
  for (const cr of c.creatures) {
    if (cr.kind === "player") {
      const ch = name(g, "character", doc.characters[cr.seat ?? 0]);
      out.set(cr.cid, coop ? `P${(cr.seat ?? 0) + 1} ${ch}` : ch);
    } else {
      const base = cr.monster ? name(g, "monster", cr.monster) : `#${cr.cid}`;
      const n = (seen.get(cr.monster ?? "") ?? 0) + 1;
      seen.set(cr.monster ?? "", n);
      out.set(cr.cid, (total.get(cr.monster ?? "") ?? 0) > 1 ? `${base} ${n}` : base);
    }
  }
  return out;
}

export function who(names: Map<number, string>, cid: number | null | undefined): string {
  if (cid === null || cid === undefined) return "";
  return names.get(cid) ?? `#${cid}`;
}

/** What a legal action code would do, in words, given the board the action was taken on. */
export function codeLabel(code: string, a: CombatAction, g: Glossary, names: Map<number, string>): string {
  const [head, rest = ""] = code.split(":");
  const [arg, target] = rest.split(">");
  const t = target !== undefined ? ` → ${who(names, Number(target))}` : "";
  const me = a.state.players.find((p) => p.seat === a.player);
  switch (head) {
    case "play": {
      const card = me?.hand[Number(arg)];
      return `${card ? name(g, "card", card.card) : `card ${arg}`}${t}`;
    }
    case "potion": {
      const p = me?.potions[Number(arg)];
      return `Drink ${p ? name(g, "potion", p) : `potion ${arg}`}${t}`;
    }
    case "discard_potion": {
      const p = me?.potions[Number(arg)];
      return `Discard ${p ? name(g, "potion", p) : `potion ${arg}`}`;
    }
    case "end_turn":
      return "End turn";
    case "select":
      return `Pick ${a.choice?.options[Number(arg)] ?? arg}`;
    case "deselect":
      return `Unpick ${a.choice?.options[Number(arg)] ?? arg}`;
    case "confirm":
      return "Confirm";
    case "skip":
      return "Skip";
    default:
      return code;
  }
}

/** The action taken, in words. */
export function actionLabel(a: CombatAction, g: Glossary, names: Map<number, string>): string {
  const code = a.legal[a.taken];
  const base = code ? codeLabel(code, a, g, names) : a.kind;
  return a.kind === "play" ? `Play ${base}` : base;
}

export type Tone = "" | "good" | "bad" | "dim";

export interface EventLine {
  text: string;
  /** The source, by name (`Strike`, `Screaming Flagon`, `Poison`). */
  by?: string;
  tone: Tone;
}

export interface EventSection {
  /** `Your turn`, `Enemy turn`, or the action itself. */
  title: string;
  lines: EventLine[];
}

function signed(n: number): string {
  return n >= 0 ? `+${n}` : `−${-n}`;
}

/**
 * An action's events as readable sections: what the action itself did, then (after an end of
 * turn) the enemy turn and the start of the next turn. Draws are merged into one line, and the
 * bookkeeping moves (a played card going to the discard pile) are left out.
 */
export function describeEvents(events: Event[], g: Glossary, names: Map<number, string>, first = "This action"): EventSection[] {
  const sections: EventSection[] = [{ title: first, lines: [] }];
  let cur = sections[0];
  let draws: string[] | null = null;
  const flushDraws = () => {
    if (draws && draws.length) cur.lines.push({ text: `Drew ${draws.join(", ")}`, tone: "" });
    draws = null;
  };
  for (const e of events) {
    // A rule with no source (the turn's draw, the energy refill) is credited to what changed it.
    const mods = e.mods?.length ? e.mods.map((m) => name(g, m.kind, m.id)).join(", ") : undefined;
    const by = e.by ? name(g, e.by.kind, e.by.id) : mods;
    const push = (text: string, tone: Tone = "") => {
      flushDraws();
      cur.lines.push({ text, by, tone });
    };
    switch (e.t) {
      case "turn":
        flushDraws();
        cur = { title: e.side === "enemy" ? "Enemy turn" : `Your turn (round ${e.round})`, lines: [] };
        sections.push(cur);
        break;
      case "draw":
        (draws ??= []).push(name(g, "card", e.card));
        break;
      case "play":
        push(`${who(names, e.seat)} played ${name(g, "card", e.card)}${e.target != null ? ` → ${who(names, e.target)}` : ""}`);
        break;
      case "move":
        if (e.from === "play" || (e.from === "draw" && e.to === "hand")) break;
        if (e.to === "exhaust") push(`Exhausted ${name(g, "card", e.card)}`, "dim");
        else if (e.from === "hand" && e.to === "discard") push(`Discarded ${name(g, "card", e.card)}`, "dim");
        else if (e.from === "none" || e.from === "deck") push(`${name(g, "card", e.card)} added to ${e.to}`, "dim");
        else push(`${name(g, "card", e.card)}: ${e.from} → ${e.to}`, "dim");
        break;
      case "shuffle":
        push("Shuffled the discard pile into the draw pile", "dim");
        break;
      case "damage": {
        const blocked = e.blocked ? ` (${e.blocked} blocked)` : "";
        const died = e.killed ? `, ${who(names, e.tgt)} died` : "";
        const text =
          e.src != null && e.src !== e.tgt
            ? `${who(names, e.src)} hit ${who(names, e.tgt)} for ${e.unblocked}${blocked}${died}`
            : `${who(names, e.tgt)} took ${e.unblocked}${blocked}${died}`;
        // The attacker itself as the source says nothing new.
        const self = e.by?.kind === "monster" && e.by.cid === e.src;
        flushDraws();
        cur.lines.push({ text, by: self ? undefined : by, tone: e.unblocked > 0 ? "bad" : "dim" });
        break;
      }
      case "block":
        push(`${who(names, e.tgt)} gained ${e.amount} block`);
        break;
      case "heal":
        push(`${who(names, e.tgt)} healed ${e.amount}`, "good");
        break;
      case "max_hp":
        push(`${who(names, e.tgt)} max HP ${signed(e.delta)}`, e.delta > 0 ? "good" : "bad");
        break;
      case "power":
        push(`${who(names, e.tgt)}: ${name(g, "power", e.id)} ${signed(e.amount)} (${e.total})`);
        break;
      case "power_removed":
        push(`${who(names, e.tgt)}: ${name(g, "power", e.id)} wore off`, "dim");
        break;
      case "died":
        push(`${who(names, e.cid)} died`, "bad");
        break;
      case "spawn":
        push(`${e.monster ? name(g, "monster", e.monster) : who(names, e.cid)} appeared`);
        break;
      case "monster_move":
        push(`${who(names, e.cid)} used ${e.name}`);
        break;
      case "energy":
        push(`Energy ${signed(e.delta)}`, "dim");
        break;
      case "hand_draw":
        push(`Draws ${e.count} cards this turn`, "dim");
        break;
      case "stars":
        push(`Stars ${signed(e.delta)}`, "dim");
        break;
      case "gold":
        push(`Gold ${signed(e.delta)}`, e.delta > 0 ? "good" : "bad");
        break;
      case "combat_start":
        push("The fight began", "dim");
        break;
      case "combat_end":
        push(e.victory ? "The fight was won" : "The fight was lost", e.victory ? "good" : "bad");
        break;
      case "potion":
        push(`Drank ${name(g, "potion", e.id)}`);
        break;
      case "relic":
        push(`Got ${name(g, "relic", e.id)}`, "good");
        break;
      case "channel":
        push(`Channeled ${name(g, "orb", e.orb)}`);
        break;
      case "evoke":
        push(`Evoked ${name(g, "orb", e.orb)}`);
        break;
      case "text":
        push(e.text, "dim");
        break;
    }
  }
  flushDraws();
  return sections.filter((s, i) => i === 0 || s.lines.length > 0);
}

/** Per action: the HP of player `seat` and of all enemies together, before the action. */
export function fightSeries(c: Combat, seat: number): { hp: number; enemyHp: number }[] {
  return c.actions.map((a) => ({
    hp: a.state.players[seat]?.hp ?? 0,
    enemyHp: a.state.enemies.reduce((s, e) => s + Math.max(0, e.hp), 0),
  }));
}

/** The most recent pile contents for player `seat` at or before action `i` (they are only recorded once a round). */
export function pilesAt(c: Combat, i: number, seat: number): { round: number; piles: NonNullable<Combat["actions"][number]["state"]["players"][number]["piles"]> } | null {
  for (let j = i; j >= 0; j--) {
    const p = c.actions[j].state.players.find((x) => x.seat === seat)?.piles;
    if (p) return { round: c.actions[j].round, piles: p };
  }
  return null;
}

/** How one creature changed over an action. */
export interface CreatureDelta {
  hp: number;
  block: number;
  /** Power id -> change in amount (a new power's full amount; a removed one's negative). */
  powers: Map<string, number>;
  died: boolean;
}

type Creatureish = { hp: number; block: number; powers?: { id: string; amount: number }[] };

function diffCreature(a: Creatureish, b: Creatureish | undefined): CreatureDelta {
  const powers = new Map<string, number>();
  const before = new Map((a.powers ?? []).map((p) => [p.id, p.amount]));
  const after = new Map((b?.powers ?? []).map((p) => [p.id, p.amount]));
  for (const [id, n] of after) if ((before.get(id) ?? 0) !== n) powers.set(id, n - (before.get(id) ?? 0));
  for (const [id, n] of before) if (!after.has(id)) powers.set(id, -n);
  return { hp: (b?.hp ?? 0) - a.hp, block: (b?.block ?? 0) - a.block, powers, died: !b || b.hp <= 0 };
}

/**
 * What action `i` changed, per creature (combat id): the board before the next action minus the
 * board before this one. An end of turn therefore includes the enemies' turn. The last action of
 * a fight has no next board; its own events give the HP changes and deaths.
 */
export function actionDeltas(c: Combat, i: number): Map<number, CreatureDelta> {
  const out = new Map<number, CreatureDelta>();
  const a = c.actions[i].state;
  const next = c.actions[i + 1]?.state;
  if (next) {
    for (const p of a.players) out.set(p.seat, diffCreature(p, next.players.find((q) => q.seat === p.seat)));
    for (const e of [...a.enemies, ...(a.pets ?? [])]) {
      const b = [...next.enemies, ...(next.pets ?? [])].find((x) => x.cid === e.cid);
      out.set(e.cid, diffCreature(e, b));
    }
    return out;
  }
  const blank = (): CreatureDelta => ({ hp: 0, block: 0, powers: new Map(), died: false });
  for (const e of c.actions[i].events) {
    if (e.t === "damage") {
      const d = out.get(e.tgt) ?? blank();
      d.hp -= e.unblocked;
      out.set(e.tgt, d);
    } else if (e.t === "heal") {
      const d = out.get(e.tgt) ?? blank();
      d.hp += e.amount;
      out.set(e.tgt, d);
    } else if (e.t === "died") {
      const d = out.get(e.cid) ?? blank();
      d.died = true;
      out.set(e.cid, d);
    }
  }
  return out;
}

/** An intent's damage per hit against player `seat` (0 for non-attacks). */
export function intentDamage(i: IntentState, seat: number): number {
  return i.damage?.[seat] ?? i.damage?.[0] ?? 0;
}

/** Damage the enemies intend this turn against player `seat`, and what gets through `block`. */
export function incoming(state: CombatAction["state"], block: number, seat = 0): { total: number; through: number } {
  const total = state.enemies.reduce((s, e) => s + (e.intents ?? []).reduce((t, i) => t + intentDamage(i, seat) * (i.hits ?? 1), 0), 0);
  return { total, through: Math.max(0, total - block) };
}

/** Each player's relics as of action `index` (an action records them only when they changed). */
export function relicsAt(c: Combat, index: number): Map<number, RelicState[]> {
  const out = new Map<number, RelicState[]>();
  for (let i = 0; i <= index && i < c.actions.length; i++)
    for (const p of c.actions[i].state.players) if (p.relics) out.set(p.seat, p.relics);
  return out;
}
