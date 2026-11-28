import type { CombatAction, CombatPlayerState, CombatState, CreatureState, Glossary, IntentState, PowerState } from "../schema.gen";
import { entry, name } from "../derive/names";
import { TipBox } from "./bits";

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

function Powers({ list, g }: { list?: PowerState[]; g: Glossary }) {
  if (!list?.length) return null;
  return (
    <div className="chips">
      {list.map((p, i) => {
        const debuff = entry(g, "power", p.id)?.kind === "debuff";
        return (
          <span key={i} className={`chip tip power${debuff ? " debuff" : ""}`}>
            {name(g, "power", p.id)} <b className="num">{p.amount}</b>
            <TipBox g={g} kind="power" id={p.id} />
          </span>
        );
      })}
    </div>
  );
}

function intentText(i: IntentState): string {
  if (i.kind === "attack" || i.kind === "death_blow") return `${i.kind === "death_blow" ? "Death blow" : "Attack"} ${i.damage ?? "?"}${(i.hits ?? 1) > 1 ? `×${i.hits}` : ""}`;
  if (i.kind === "status") return `Status ${i.cards ?? ""}`.trim();
  return i.kind.replace("_", " ").replace(/^./, (c) => c.toUpperCase());
}

function Enemy({ e, g, label, targeted }: { e: CreatureState; g: Glossary; label: string; targeted: boolean }) {
  const incoming = (e.intents ?? []).reduce((s, i) => s + (i.damage ?? 0) * (i.hits ?? (i.damage ? 1 : 0)), 0);
  return (
    <div className={`creature${targeted ? " targeted" : ""}`}>
      <div className="cname">
        <span className="tip">
          {label}
          {e.monster && <TipBox g={g} kind="monster" id={e.monster} />}
        </span>
      </div>
      <HpBar hp={e.hp} max={e.max_hp} block={e.block} />
      <div className="intent">
        {(e.intents ?? []).map((i, k) => (
          <span key={k} className={`chip${i.kind === "attack" || i.kind === "death_blow" ? " attack" : ""}`}>
            {intentText(i)}
          </span>
        ))}
        {e.next_move && <span className="faint">{e.next_move}</span>}
        {incoming > 0 && (e.intents?.length ?? 0) > 1 && <span className="faint num">= {incoming}</span>}
      </div>
      <Powers list={e.powers} g={g} />
    </div>
  );
}

function Player({ p, g, label, acting, onPiles }: { p: CombatPlayerState; g: Glossary; label: string; acting: boolean; onPiles: () => void }) {
  return (
    <div className={`creature player${acting ? " acting" : ""}`}>
      <div className="cname">
        {label}
        {p.ended_turn && <span className="tag" style={{ marginLeft: 6 }}>ended turn</span>}
      </div>
      <HpBar hp={p.hp} max={p.max_hp} block={p.block} />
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
      <Powers list={p.powers} g={g} />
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
export default function Board({ a, g, names, onPiles }: { a: CombatAction; g: Glossary; names: Map<number, string>; onPiles: (seat: number) => void }) {
  const s: CombatState = a.state;
  const me = s.players.find((p) => p.seat === a.player);
  return (
    <div className="board">
      <div className="side enemies">
        {s.enemies.map((e) => (
          <Enemy key={e.cid} e={e} g={g} label={names.get(e.cid) ?? `#${e.cid}`} targeted={a.target === e.cid} />
        ))}
        {s.enemies.length === 0 && <span className="dim">No enemies left.</span>}
      </div>
      <div className="side allies">
        {s.players.map((p) => (
          <Player key={p.seat} p={p} g={g} label={names.get(p.seat) ?? `P${p.seat + 1}`} acting={p.seat === a.player && s.players.length > 1} onPiles={() => onPiles(p.seat)} />
        ))}
        {(s.pets ?? []).map((pet) => (
          <Enemy key={pet.cid} e={pet} g={g} label={names.get(pet.cid) ?? `#${pet.cid}`} targeted={a.target === pet.cid} />
        ))}
      </div>
      {me && (
        <div className="hand">
          {me.hand.map((h, i) => {
            const played = a.kind === "play" && h.uid === a.uid;
            const e = entry(g, "card", h.card);
            return (
              // During a choice (discard, exhaust, ...) the hand is what is picked from, not played.
              <div key={i} className={`hcard tip${played ? " played" : ""}${h.playable || a.choice ? "" : " unplayable"}`}>
                <div className="hcost num">{h.cost || "–"}</div>
                <div className="hname">{name(g, "card", h.card)}</div>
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
