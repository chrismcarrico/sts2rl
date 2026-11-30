import type { Changes, Glossary } from "../schema.gen";
import { entry, kindClass, name } from "../derive/names";

/** Glossary text for `kind`/`id`, as a hover card. */
export function TipBox({ g, kind, id, extra }: { g: Glossary; kind: string; id: string; extra?: string | null }) {
  const e = entry(g, kind, id);
  const meta = [e?.cost !== undefined && e?.cost !== null ? `cost ${e.cost}` : null, e?.kind, e?.rarity].filter(Boolean).join(" · ");
  if (!e && !extra) return null;
  return (
    <span className="tipbox">
      <div className="tt">
        {e?.name ?? name(g, kind, id)}
        {e?.unported && <span className="tag warn" style={{ marginLeft: 6 }}>unported</span>}
      </div>
      {meta && <div className="meta">{meta}</div>}
      {e?.text && <div style={{ whiteSpace: "pre-line" }}>{e.text}</div>}
      {extra && <div style={{ whiteSpace: "pre-line" }}>{extra}</div>}
    </span>
  );
}

export function Named({ g, kind, id, prefix }: { g: Glossary; kind: string; id: string; prefix?: string }) {
  return (
    <span className="tip" style={{ cursor: "help" }}>
      {prefix}
      {name(g, kind, id)}
      <TipBox g={g} kind={kind} id={id} />
    </span>
  );
}

function signed(n: number): string {
  return n > 0 ? `+${n}` : `−${-n}`;
}

/** What changed for one player: HP, gold, cards, relics, potions. */
export function ChangeChips({ c, g, hpInvalid }: { c: Changes; g: Glossary; hpInvalid?: boolean }) {
  const chips: React.ReactNode[] = [];
  const delta = (k: string, n: number, label: string) =>
    n !== 0 &&
    chips.push(
      <span key={k} className={`chip delta num ${n > 0 ? "good" : "bad"}`}>
        {signed(n)} {label}
      </span>,
    );
  if (!hpInvalid) delta("hp", c.hp ?? 0, "HP");
  delta("max", c.max_hp ?? 0, "max HP");
  delta("gold", c.gold ?? 0, "gold");
  const item = (key: string, sign: string, cls: string, kind: string, id: string) => (
    <span key={key} className={`chip tip ${cls} ${kindClass(g, kind, id)}`}>
      <span style={{ fontWeight: 700 }}>{sign}</span>
      {kind !== "card" && <span className="faint">{kind}</span>}
      {name(g, kind, id)}
      <TipBox g={g} kind={kind} id={id} />
    </span>
  );
  c.cards_added?.forEach((id, i) => chips.push(item(`ca${i}`, "+", "good", "card", id)));
  c.cards_upgraded?.forEach((id, i) => chips.push(item(`cu${i}`, "↑", "", "card", id)));
  c.cards_modded?.forEach((id, i) => chips.push(item(`cm${i}`, "✦", "", "card", id)));
  c.cards_removed?.forEach((id, i) => chips.push(item(`cr${i}`, "−", "bad", "card", id)));
  c.relics_added?.forEach((id, i) => chips.push(item(`ra${i}`, "+", "good", "relic", id)));
  c.relics_removed?.forEach((id, i) => chips.push(item(`rr${i}`, "−", "bad", "relic", id)));
  c.potions_added?.forEach((id, i) => chips.push(item(`pa${i}`, "+", "", "potion", id)));
  c.potions_removed?.forEach((id, i) => chips.push(item(`pr${i}`, "−", "", "potion", id)));
  if (chips.length === 0) return null;
  return <div className="chips">{chips}</div>;
}
