import { useState } from "react";
import { Link, useParams } from "react-router";
import type { Combat, Decision, Floor, Glossary, Item, OptionInfo, RunDoc, SourceStat, Step } from "../schema.gen";
import { type Block, groupItems } from "../derive/blocks";
import { hpInvalid as hpInvalidOf } from "../derive/augments";
import { Icon } from "./Icon";
import { UNLIKELY, pct, probOf, valueOf } from "../derive/policy";
import { KIND_LABEL, entry, kindClass, name, rarityClass, roomName } from "../derive/names";
import { ChangeChips, Named, TipBox } from "./bits";


/** The glossary category and id an option's tip comes from. */
function optionRef(o: OptionInfo): [string, string] | null {
  if (!o.id) return o.relic ? ["relic", o.relic] : null;
  if (o.kind === "card" || o.kind === "shop_card") return ["card", o.id];
  if (o.kind === "relic" || o.kind === "shop_relic" || o.kind === "alt") return ["relic", o.id];
  if (o.kind === "potion" || o.kind === "shop_potion") return ["potion", o.id];
  if (o.relic) return ["relic", o.relic];
  return null;
}

/** An event, relic or card that raised a choice (not a plain room type). */
function sourceName(g: Glossary, id: string | null | undefined): string | null {
  if (!id) return null;
  for (const kind of ["event", "relic", "card"]) if (entry(g, kind, id)) return name(g, kind, id);
  return null;
}

/** `left`: an option passed over (faded; not struck through even if it was unaffordable). */
function OptionChip({ o, g, picked, left }: { o: OptionInfo; g: Glossary; picked: boolean; left?: boolean }) {
  const ref = optionRef(o);
  const text = [o.text, o.cards ? o.cards.map((c) => name(g, "card", c)).join(", ") : null].filter(Boolean).join("\n");
  const hasTip = ref || text;
  const tint = ref ? kindClass(g, ref[0], ref[1]) : o.kind === "gold" ? "k-gold" : "";
  const rar = ref && ref[0] === "card" ? rarityClass(g, ref[1]) : "";
  const p = probOf(o);
  const unlikely = picked && p !== undefined && p < UNLIKELY;
  return (
    <span
      className={`chip ${tint}${hasTip ? " tip" : ""}${picked ? " picked" : ""}${unlikely ? " unlikely" : ""}${left ? " left" : o.disabled ? " disabled" : ""}`}
      title={unlikely ? `The agent gave this only ${pct(p!)}` : undefined}
    >
      {rar && <span className={`rar ${rar}`} />}
      {o.label}
      {p !== undefined && <span className="prob num">{pct(p)}</span>}
      {o.cost != null && <span className="cost num">{o.cost}g</span>}
      {hasTip && (ref ? <TipBox g={g} kind={ref[0]} id={ref[1]} extra={text || null} /> : <TipBox g={g} kind="" id="" extra={text} />)}
    </span>
  );
}

/** An event page's (or its closing) text: the first line, the rest on request. */
function EventText({ text, closing }: { text: string; closing?: boolean }) {
  const [first, ...rest] = text.split(/\n+/);
  const cls = `event-text${closing ? " closing" : ""}`;
  if (rest.length === 0 && first.length <= 160) return <div className={cls}>{first}</div>;
  return (
    <details className={cls}>
      <summary>{first.length > 160 ? `${first.slice(0, 160)}…` : first}</summary>
      {text}
    </details>
  );
}

function DecisionRow({ d, g, coop, hpInvalid }: { d: Decision; g: Glossary; coop: boolean; hpInvalid: boolean }) {
  const picked = new Set(d.picked);
  // Leaving a rewards screen or a shop: nothing picked, the rest left behind.
  if (d.skipped && (d.kind === "Rewards" || d.kind === "Shop")) {
    const left = d.options.filter((o) => !o.disabled).map((o) => o.label);
    return (
      <div className="item quiet">
        <div className="kind">{KIND_LABEL[d.kind] ?? d.kind}</div>
        <div className="body">
          <span>
            {coop && <span className="seat-badge">P{d.player + 1}</span>} {d.kind === "Shop" ? "Left the shop" : "Moved on"}
            {left.length > 0 && <> · left {left.join(", ")}</>}
          </span>
        </div>
      </div>
    );
  }
  const title = d.kind === "Map" ? `${coop ? "Voted for" : "Went to"} ${d.options[d.picked[0]]?.label ?? "?"}` : d.title;
  return (
    <div className="item">
      <div className="kind">{KIND_LABEL[d.kind] ?? d.kind}</div>
      <div className="body">
        <div className="head">
          {coop && <span className="seat-badge">P{d.player + 1}</span>}
          <span className="t">{title}</span>
          {d.prompt && d.prompt !== title && <span className="dim">{d.prompt}</span>}
          {sourceName(g, d.source) && <span className="faint">from {sourceName(g, d.source)}</span>}
          {d.skipped && <span className="tag">skipped</span>}
          {valueOf(d) !== undefined && (
            <span className="faint num" title="The agent's value estimate here">
              value {valueOf(d)!.toFixed(2)}
            </span>
          )}
          {d.unfinished && <span className="tag warn">unfinished</span>}
        </div>
        {d.page && <EventText text={d.page} />}
        <div className="chips">
          {d.options.map((o, i) => (
            <OptionChip key={i} o={o} g={g} picked={picked.has(i)} />
          ))}
        </div>
        {d.changes.map((c) => (
            <div key={c.seat} style={{ display: "flex", gap: 6, alignItems: "center" }}>
              {coop && <span className="seat-badge">P{c.seat + 1}</span>}
              <ChangeChips c={c} g={g} hpInvalid={hpInvalid} />
            </div>
          ))}
        {d.closing && <EventText text={d.closing} closing />}
      </div>
    </div>
  );
}

function SourceTable({ rows, g, enemy }: { rows: SourceStat[]; g: Glossary; enemy?: boolean }) {
  const [all, setAll] = useState(false);
  if (rows.length === 0) return null;
  const shown = all ? rows : rows.slice(0, 8);
  const top = Math.max(1, ...rows.map((r) => (enemy ? r.damage_to_players ?? 0 : r.damage ?? 0)));
  const cell = (n: number | undefined) => <td className={n ? "" : "zero"}>{n ?? 0}</td>;
  return (
    <table className="src">
      <thead>
        <tr>
          <th>{enemy ? "Enemy source" : "Source"}</th>
          <th>{enemy ? "Damage to you" : "Damage"}</th>
          {!enemy && <th>Block</th>}
          <th>Triggers</th>
          <th title="Damage or block amounts it changed">Modified</th>
          {!enemy && <th>Kills</th>}
        </tr>
      </thead>
      <tbody>
        {shown.map((r) => {
          const dmg = enemy ? r.damage_to_players : r.damage;
          return (
            <tr key={`${r.kind}:${r.id}`}>
              <td>
                <span className="kindtag">{r.kind}</span>
                <Named g={g} kind={r.kind} id={r.id} />
                {!!dmg && <span className="share" style={{ width: Math.max(2, (60 * dmg) / top) }} />}
              </td>
              {cell(dmg)}
              {!enemy && cell(r.block)}
              {cell(r.triggers)}
              {cell(r.modified)}
              {!enemy && cell(r.kills)}
            </tr>
          );
        })}
        {rows.length > 8 && (
          <tr>
            <td colSpan={6}>
              <button className="linkish" onClick={() => setAll(!all)}>
                {all ? "Show fewer" : `Show all ${rows.length}`}
              </button>
            </td>
          </tr>
        )}
      </tbody>
    </table>
  );
}

function CombatCard({ c, g, seat, coop, hpInvalid }: { c: Combat; g: Glossary; seat: number; coop: boolean; hpInvalid: boolean }) {
  const [enemy, setEnemy] = useState(false);
  const { batch, run } = useParams();
  const p = c.players[seat];
  const lost = p.hp_start - p.hp_end;
  const result = c.result === "win" ? "Won" : c.result === "loss" ? "Lost" : "Unfinished";
  return (
    <div className={`item combat-item${c.result === "win" ? " win" : ""}`}>
      <div className="kind">Fight</div>
      <div className="body">
        <div className="fight-head">
          <span className="t">{c.encounter ? name(g, "encounter", c.encounter) : roomName(c.room)}</span>
          <span className={c.result === "win" ? "" : "bad"}>{result}</span>
          <span className="dim num">{c.rounds} rounds</span>
          {!hpInvalid && (
            <span className={`num ${lost > 0 ? "bad" : lost < 0 ? "good" : "dim"}`}>
              {lost > 0 ? `−${lost}` : lost < 0 ? `+${-lost}` : "±0"} HP
            </span>
          )}
          <span className="dim num">
            {p.damage_dealt} dealt · {p.damage_taken} taken · {p.damage_blocked} blocked · {p.cards_played} cards · {p.potions_used} potions
          </span>
          <span className="faint">vs {c.enemies.map((m) => name(g, "monster", m)).join(", ")}</span>
          {c.actions.length > 0 && (
            <Link className="steplink" to={`/b/${encodeURIComponent(batch!)}/r/${run}/fight/${c.idx}`}>
              Step through {c.actions.length} actions →
            </Link>
          )}
        </div>
        {coop && (
          <div className="dim">
            {c.players.map((q) => `P${q.seat + 1}: ${q.damage_dealt} dealt`).join(" · ")} (showing P{seat + 1})
          </div>
        )}
        <SourceTable rows={p.sources ?? []} g={g} />
        {(c.enemy_sources?.length ?? 0) > 0 && (
          <div>
            <button className="linkish" onClick={() => setEnemy(!enemy)}>
              {enemy ? "Hide" : "Show"} what the enemies did
            </button>
            {enemy && <SourceTable rows={c.enemy_sources ?? []} g={g} enemy />}
          </div>
        )}
      </div>
    </div>
  );
}

function StepRow({ s, coop }: { s: Step; coop: boolean }) {
  return (
    <div className="item quiet">
      <div className="kind">Step</div>
      <div className="body">
        <span>
          {coop && <span className="seat-badge">P{s.player + 1}</span>} {s.label}
        </span>
      </div>
    </div>
  );
}

function MapLine({ d, coop }: { d: Decision; coop: boolean }) {
  const chosen = d.options[d.picked[0]];
  const others = d.options.filter((_, i) => !d.picked.includes(i));
  const withP = (o: OptionInfo) => {
    const p = probOf(o);
    return p === undefined ? roomName(o.id ?? o.label) : `${roomName(o.id ?? o.label)} ${pct(p)}`;
  };
  return (
    <div className="item quiet">
      <div className="kind">Path</div>
      <div className="body">
        <span>
          {coop && <span className="seat-badge">P{d.player + 1}</span>} {coop ? "Voted for" : "Went to"} <b>{chosen ? withP(chosen) : "?"}</b>
          {others.length > 0 && <span className="faint"> · over {others.map(withP).join(", ")}</span>}
        </span>
      </div>
    </div>
  );
}

function Row({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="brow">
      <span className="blabel">{label}</span>
      <div className="chips">{children}</div>
    </div>
  );
}

function RewardsBlock({ b, g, coop, hpInvalid }: { b: Extract<Block, { kind: "rewards" }>; g: Glossary; coop: boolean; hpInvalid: boolean }) {
  const cards = b.taken.filter((t) => t.option.kind === "card_reward");
  const other = b.taken.filter((t) => t.option.kind !== "card_reward");
  const steps = b.items.filter((x): x is Extract<Item, { type: "step" }> => x.type === "step");
  return (
    <div className="item">
      <div className="kind">Rewards</div>
      <div className="body">
        {coop && (
          <div>
            <span className="seat-badge">P{b.player + 1}</span>
          </div>
        )}
        {other.length > 0 && (
          <Row label="Took">
            {other.map((t, i) => (
              <OptionChip key={i} o={t.option} g={g} picked />
            ))}
          </Row>
        )}
        {cards.map((t, i) =>
          t.card ? (
            <Row key={i} label={t.card.picked ? "Card" : "Card skipped"}>
              {t.card.picked && <OptionChip o={t.card.picked} g={g} picked />}
              {t.card.others.map((o, j) => (
                <OptionChip key={j} o={o} g={g} picked={false} left />
              ))}
            </Row>
          ) : (
            <Row key={i} label="Card">
              <span className="dim">opened, nothing recorded</span>
            </Row>
          ),
        )}
        {b.left.length > 0 && (
          <Row label="Left">
            {b.left.map((o, i) => (
              <OptionChip key={i} o={o} g={g} picked={false} left />
            ))}
          </Row>
        )}
        {steps.map((s, i) => (
          <Row key={`s${i}`} label="Also">
            <span className="dim">{s.label}</span>
          </Row>
        ))}
        {b.changes.map((c) => (
          <div key={c.seat} style={{ display: "flex", gap: 6, alignItems: "center" }}>
            {coop && <span className="seat-badge">P{c.seat + 1}</span>}
            <ChangeChips c={c} g={g} hpInvalid={hpInvalid} />
          </div>
        ))}
      </div>
    </div>
  );
}

function ShopBlock({ b, g, coop, hpInvalid }: { b: Extract<Block, { kind: "shop" }>; g: Glossary; coop: boolean; hpInvalid: boolean }) {
  return (
    <div className="item">
      <div className="kind">Shop</div>
      <div className="body">
        <div className="head">
          {coop && <span className="seat-badge">P{b.player + 1}</span>}
          <span className="t">{b.bought.length ? `Bought ${b.bought.length} for ${b.spent} gold` : "Bought nothing"}</span>
        </div>
        {b.bought.length > 0 && (
          <Row label="Bought">
            {b.bought.map((x, i) => (
              <span key={i} style={{ display: "inline-flex", gap: 6, alignItems: "center" }}>
                <OptionChip o={x.option} g={g} picked />
                {x.removed && <span className="dim">removed {x.removed.label}</span>}
              </span>
            ))}
          </Row>
        )}
        {b.left.length > 0 && (
          <Row label="Left on sale">
            {b.left.map((o, i) => (
              <OptionChip key={i} o={o} g={g} picked={false} left />
            ))}
          </Row>
        )}
        {b.changes.map((c) => (
          <div key={c.seat} style={{ display: "flex", gap: 6, alignItems: "center" }}>
            {coop && <span className="seat-badge">P{c.seat + 1}</span>}
            <ChangeChips c={c} g={g} hpInvalid={hpInvalid} />
          </div>
        ))}
      </div>
    </div>
  );
}

function BlockView({ b, g, seat, coop, hpInvalid }: { b: Block; g: Glossary; seat: number; coop: boolean; hpInvalid: boolean }) {
  switch (b.kind) {
    case "map":
      return <MapLine d={b.d} coop={coop} />;
    case "rewards":
      return <RewardsBlock b={b} g={g} coop={coop} hpInvalid={hpInvalid} />;
    case "shop":
      return <ShopBlock b={b} g={g} coop={coop} hpInvalid={hpInvalid} />;
    case "decision":
      return <DecisionRow d={b.d} g={g} coop={coop} hpInvalid={hpInvalid} />;
    case "combat":
      return <CombatCard c={b.c} g={g} seat={seat} coop={coop} hpInvalid={hpInvalid} />;
    case "step":
      return <StepRow s={b.s} coop={coop} />;
  }
}

function Res({ k, a, b, hpInvalid }: { k: string; a: number; b: number; hpInvalid?: boolean }) {
  const d = b - a;
  return (
    <span className="num">
      <span className="k">{k}</span>
      {hpInvalid ? "—" : a === b ? a : <>{a} → {b} <span className={d > 0 ? "good" : "bad"}>({d > 0 ? `+${d}` : `−${-d}`})</span></>}
    </span>
  );
}

export default function FloorPanel({ doc, index, seat, onSelect }: { doc: RunDoc; index: number; seat: number; onSelect: (i: number) => void }) {
  const f: Floor = doc.floors[index];
  const g = doc.glossary;
  const coop = doc.characters.length > 1;
  const hpInvalid = hpInvalidOf(doc);
  const e = f.enter[seat];
  const x = f.exit[seat] ?? e;
  const where = f.encounter ? name(g, "encounter", f.encounter) : f.event ? name(g, "event", f.event) : null;
  const myChanges = f.changes.find((c) => c.seat === seat);
  return (
    <div className="floor">
      <div className="floor-title">
        <h2 className="num">Floor {f.floor}</h2>
        <span>
          <Icon name={f.room} /> {roomName(f.room)}
        </span>
        {f.point === "Unknown" && <span className="faint">(? room)</span>}
        {where && <span className="dim">{where}</span>}
        <span className="faint">act {f.act}</span>
        <div className="nav">
          <button disabled={index === 0} onClick={() => onSelect(index - 1)} title="Previous floor (←)">
            ←
          </button>
          <button disabled={index === doc.floors.length - 1} onClick={() => onSelect(index + 1)} title="Next floor (→)">
            →
          </button>
        </div>
      </div>
      <div className="res">
        <Res k="HP" a={e.hp} b={x.hp} hpInvalid={hpInvalid} />
        <Res k="Max HP" a={e.max_hp} b={x.max_hp} hpInvalid={hpInvalid} />
        <Res k="Gold" a={e.gold} b={x.gold} />
        <Res k="Deck" a={e.deck.length} b={x.deck.length} />
        <Res k="Relics" a={e.relics.length} b={x.relics.length} />
      </div>
      {myChanges && (
        <div style={{ marginBottom: 12 }}>
          <ChangeChips c={myChanges} g={g} hpInvalid={hpInvalid} />
        </div>
      )}
      <div className="items">
        {groupItems(f.items).map((b, i) => (
          <BlockView key={i} b={b} g={g} seat={seat} coop={coop} hpInvalid={hpInvalid} />
        ))}
        {f.items.length === 0 && <div className="dim">Nothing happened here.</div>}
      </div>
    </div>
  );
}
