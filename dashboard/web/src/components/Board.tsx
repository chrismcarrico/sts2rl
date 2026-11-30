import type { CombatAction, CombatPlayerState, CombatState, CreatureState, Glossary, IntentState, PowerState, RelicState } from "../schema.gen";
import { cardTypeClass, entry, name, rarityClass } from "../derive/names";
import { TipBox } from "./bits";
import { Icon } from "./Icon";
import { type CreatureDelta, incoming, intentDamage } from "../derive/fight";

const NONE: CreatureDelta = { hp: 0, block: 0, powers: new Map(), died: false };

/** What the action does to this creature: HP, block, death. */
function DeltaBadges({ d, hpInvalid }: { d: CreatureDelta; hpInvalid?: boolean }) {
  const parts: React.ReactNode[] = [];
  if (d.died) parts.push(<span key="d" className="dbadge bad">dies</span>);
  else if (d.hp && !hpInvalid) parts.push(<span key="h" className={`dbadge ${d.hp < 0 ? "bad" : "good"}`}>{d.hp > 0 ? `+${d.hp}` : `−${-d.hp}`} HP</span>);
  if (d.block && !d.died) parts.push(<span key="b" className="dbadge blk">{d.block > 0 ? `+${d.block}` : `−${-d.block}`} block</span>);
  if (!parts.length) return null;
  return <div className="dbadges" title="What this action changes (by the next action; an end of turn includes the enemy turn)">{parts}</div>;
}

function HpBar({ hp, max, block }: { hp: number; max: number; block: number }) {
  const frac = max > 0 ? Math.max(0, Math.min(1, hp / max)) : 0;
  return (
    <div className="hpbar" title={`${hp}/${max} HP${block ? `, ${block} block` : ""}`}>
      <div className="fill" style={{ width: `${frac * 100}%` }} />
      <span className="txt num">
        {hp}/{max}
        {block > 0 && <span className="blk"> ⛨{block}</span>}
      </span>
    </div>
  );
}

function Powers({ list, g, delta }: { list?: PowerState[]; g: Glossary; delta?: CreatureDelta }) {
  const added = [...(delta?.powers ?? new Map<string, number>())].filter(([id, n]) => n > 0 && !(list ?? []).some((p) => p.id === id));
  if (!list?.length && !added.length) return null;
  return (
    <div className="chips">
      {(list ?? []).map((p, i) => {
        const debuff = entry(g, "power", p.id)?.kind === "debuff";
        const ch = delta?.powers.get(p.id);
        return (
          <span key={i} className={`chip tip power${debuff ? " debuff" : ""}`}>
            {name(g, "power", p.id)} <b className="num">{p.amount}</b>
            {ch !== undefined && ch !== -p.amount && <span className={`num pdelta ${ch > 0 ? "up" : "down"}`}>{ch > 0 ? `+${ch}` : `−${-ch}`}</span>}
            {ch === -p.amount && <span className="pdelta down">wears off</span>}
            <TipBox g={g} kind="power" id={p.id} />
          </span>
        );
      })}
      {added.map(([id, n]) => (
          <span key={`new-${id}`} className="chip tip power newpower">
            {name(g, "power", id)} <b className="num">{n}</b> <span className="pdelta up">new</span>
            <TipBox g={g} kind="power" id={id} />
          </span>
        ))}
    </div>
  );
}

/** `seat`: whose damage to show (attack damage depends on the target). */
function intentText(i: IntentState, seat: number): string {
  if (i.kind === "attack" || i.kind === "death_blow") return `${i.kind === "death_blow" ? "Death blow" : "Attack"} ${i.damage?.length ? intentDamage(i, seat) : "?"}${(i.hits ?? 1) > 1 ? `×${i.hits}` : ""}`;
  if (i.kind === "status") return `Status ${i.cards ?? ""}`.trim();
  return i.kind.replace("_", " ").replace(/^./, (c) => c.toUpperCase());
}

/** Co-op: the damage against each player, when it differs between them. */
function perPlayer(i: IntentState, names: string[]): string | undefined {
  const d = i.damage ?? [];
  if (d.length < 2 || d.every((x) => x === d[0])) return undefined;
  return d.map((x, k) => `${names[k] ?? `P${k + 1}`}: ${x}`).join(", ");
}

function Enemy({ e, g, label, targeted, delta, seat, players }: { e: CreatureState; g: Glossary; label: string; targeted: boolean; delta: CreatureDelta; seat: number; players: string[] }) {
  const incoming = (e.intents ?? []).reduce((s, i) => s + intentDamage(i, seat) * (i.hits ?? 1), 0);
  return (
    <div className={`creature${targeted ? " targeted" : ""}`}>
      <div className="cname">
        <span className="tip">
          {label}
          {e.monster && <TipBox g={g} kind="monster" id={e.monster} />}
        </span>
      </div>
      <HpBar hp={e.hp} max={e.max_hp} block={e.block} />
      <DeltaBadges d={delta} />
      <div className="intent">
        {(e.intents ?? []).map((i, k) => (
          <span key={k} className={`chip${i.kind === "attack" || i.kind === "death_blow" ? " attack" : ""}`} title={perPlayer(i, players)}>
            <Icon name={i.kind} className="intent-icon" />
            {intentText(i, seat)}
            {perPlayer(i, players) && <span className="faint"> *</span>}
          </span>
        ))}
        {e.next_move && <span className="faint">{e.next_move}</span>}
        {incoming > 0 && (e.intents?.length ?? 0) > 1 && <span className="faint num">= {incoming}</span>}
      </div>
      <Powers list={e.powers} g={g} delta={delta} />
    </div>
  );
}

function Player({
  p,
  g,
  label,
  acting,
  onPiles,
  delta,
  inc,
  hpInvalid,
  relics,
}: {
  relics: RelicState[];
  p: CombatPlayerState;
  g: Glossary;
  label: string;
  acting: boolean;
  onPiles: () => void;
  delta: CreatureDelta;
  inc: { total: number; through: number } | null;
  hpInvalid: boolean;
}) {
  return (
    <div className={`creature player${acting ? " acting" : ""}`}>
      <div className="cname">
        {label}
        {p.ended_turn && <span className="tag" style={{ marginLeft: 6 }}>ended turn</span>}
      </div>
      <HpBar hp={p.hp} max={p.max_hp} block={p.block} />
      <DeltaBadges d={delta} hpInvalid={hpInvalid} />
      {inc && inc.total > 0 && (
        <div className="incoming num" title="The enemies' intended damage this turn against your block (before anything else you play)">
          Incoming <b>{inc.total}</b> · block {p.block} → <b className={inc.through > 0 ? "bad" : "good"}>{inc.through > 0 ? `up to ${inc.through} through` : "all blocked"}</b>
        </div>
      )}
      <div className="pstats num">
        <span title="Energy">
          <span className="k">energy</span>
          {p.energy}/{p.max_energy}
        </span>
        {!!p.stars && (
          <span>
            <span className="k">stars</span>
            {p.stars}
          </span>
        )}
        <button className="linkish" onClick={onPiles} title="Pile contents">
          draw {p.draw} · discard {p.discard} · exhaust {p.exhaust}
        </button>
      </div>
      <Powers list={p.powers} g={g} delta={delta} />
      {relics.some((r) => r.counter != null || r.used_up) && (
        <div className="chips" title="Relics with a counter, or used up">
          {relics
            .filter((r) => r.counter != null || r.used_up)
            .map((r, i) => (
              <span key={i} className={`chip tip${r.used_up ? " used-up" : ""}`}>
                {name(g, "relic", r.key)}
                {r.counter != null && <b className="num"> {r.counter}</b>}
                <TipBox g={g} kind="relic" id={r.key} />
              </span>
            ))}
        </div>
      )}
      {!!p.orbs?.length && (
        <div className="chips">
          <span className="faint">orbs {p.orbs.length}/{p.orb_slots ?? 0}</span>
          {p.orbs.map((o, i) => (
            <span key={i} className="chip tip">
              {name(g, "orb", o.id)} <span className="faint num">{o.passive}/{o.evoke}</span>
              <TipBox g={g} kind="orb" id={o.id} extra={`passive ${o.passive}, evoke ${o.evoke}`} />
            </span>
          ))}
        </div>
      )}
      {p.potions.some((x) => x) && (
        <div className="chips">
          {p.potions.map((x, i) =>
            x ? (
              <span key={i} className="chip tip">
                {name(g, "potion", x)}
                <TipBox g={g} kind="potion" id={x} />
              </span>
            ) : null,
          )}
        </div>
      )}
    </div>
  );
}

/** The board before action `a`: enemies, the players, and the acting player's hand. */
export default function Board({
  a,
  g,
  names,
  onPiles,
  deltas,
  hpInvalid,
  relics,
}: {
  relics: Map<number, RelicState[]>;
  a: CombatAction;
  g: Glossary;
  names: Map<number, string>;
  onPiles: (seat: number) => void;
  deltas: Map<number, CreatureDelta>;
  hpInvalid: boolean;
}) {
  const s: CombatState = a.state;
  const me = s.players.find((p) => p.seat === a.player);
  const players = s.players.map((p) => names.get(p.seat) ?? `P${p.seat + 1}`);
  return (
    <div className="board">
      <div className="side enemies">
        {s.enemies.map((e) => (
          <Enemy key={e.cid} e={e} g={g} label={names.get(e.cid) ?? `#${e.cid}`} targeted={a.target === e.cid} delta={deltas.get(e.cid) ?? NONE} seat={a.player} players={players} />
        ))}
        {s.enemies.length === 0 && <span className="dim">No enemies left.</span>}
      </div>
      <div className="side allies">
        {s.players.map((p) => (
          <Player
            key={p.seat}
            p={p}
            g={g}
            label={names.get(p.seat) ?? `P${p.seat + 1}`}
            acting={p.seat === a.player && s.players.length > 1}
            onPiles={() => onPiles(p.seat)}
            delta={deltas.get(p.seat) ?? NONE}
            inc={incoming(s, p.block, p.seat)}
            relics={relics.get(p.seat) ?? []}
            hpInvalid={hpInvalid}
          />
        ))}
        {(s.pets ?? []).map((pet) => (
          <Enemy key={pet.cid} e={pet} g={g} label={names.get(pet.cid) ?? `#${pet.cid}`} targeted={a.target === pet.cid} delta={deltas.get(pet.cid) ?? NONE} seat={a.player} players={players} />
        ))}
      </div>
      {me && (
        <div className="hand">
          {me.hand.map((h, i) => {
            const played = a.kind === "play" && h.uid === a.uid;
            const e = entry(g, "card", h.card);
            return (
              // During a choice (discard, exhaust, ...) the hand is what is picked from, not played.
              <div key={i} className={`hcard tip ${cardTypeClass(g, h.card)}${played ? " played" : ""}${h.playable || a.choice ? "" : " unplayable"}`}>
                <div className="hcost num">{h.cost || "–"}</div>
                <div className="hname">
                  {rarityClass(g, h.card) && <span className={`rar ${rarityClass(g, h.card)}`} />}
                  {name(g, "card", h.card)}
                </div>
                <div className="htype">{e?.kind ?? ""}</div>
                {h.mods && h.mods.length > 0 && <div className="faint">{h.mods.join(", ")}</div>}
                <TipBox g={g} kind="card" id={h.card} />
              </div>
            );
          })}
          {me.hand.length === 0 && <span className="dim">Empty hand.</span>}
        </div>
      )}
    </div>
  );
}
