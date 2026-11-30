import type { Decision, Floor, Glossary, RunDoc } from "../schema.gen";
import { groupItems } from "../derive/blocks";
import { hpInvalid as hpInvalidOf } from "../derive/augments";
import { name, roomGlyph, roomName } from "../derive/names";
import { hasIcon, Icon } from "./Icon";
import { ChangeChips } from "./bits";

/** The choices on a floor worth a word: event options, rest-site and similar picks, shop totals. */
function choiceNotes(f: Floor, seat: number): string[] {
  const out: string[] = [];
  for (const b of groupItems(f.items)) {
    if (b.kind === "shop" && b.player === seat) out.push(b.bought.length ? `shop: bought ${b.bought.length} for ${b.spent}g` : "shop: bought nothing");
    if (b.kind === "decision" && b.d.player === seat) {
      const d: Decision = b.d;
      const picked = d.picked.map((i) => d.options[i]?.label).filter(Boolean);
      if (["Event", "RestSite", "Options", "ChooseARelic", "Treasure"].includes(d.kind) && picked.length) out.push(picked.join(", "));
      if (d.kind === "Treasure" && d.skipped) out.push("left the chest");
    }
  }
  return out;
}

function FightNote({ f, seat, hpInvalid }: { f: Floor; seat: number; hpInvalid: boolean }) {
  const fights = f.items.filter((it) => it.type === "combat");
  if (!fights.length) return null;
  return (
    <>
      {fights.map((c, i) => {
        if (c.type !== "combat") return null;
        const p = c.players[seat];
        const lost = p.hp_start - p.hp_end;
        return (
          <span key={i} className={`snote ${c.result === "win" ? "" : "bad"}`}>
            {c.result === "win" ? "won" : c.result === "loss" ? "lost" : "unfinished"} in {c.rounds} {c.rounds === 1 ? "round" : "rounds"}
            {!hpInvalid && lost !== 0 && <span className={lost > 0 ? "bad" : "good"}> {lost > 0 ? `−${lost}` : `+${-lost}`} HP</span>}
          </span>
        );
      })}
    </>
  );
}

/** One line per floor: where, what happened, what changed. Click a floor to open it. */
export default function StoryView({ doc, seat, selected, onOpen }: { doc: RunDoc; seat: number; selected: number; onOpen: (i: number) => void }) {
  const g: Glossary = doc.glossary;
  const hpInvalid = hpInvalidOf(doc);
  return (
    <div className="story">
      {doc.floors.map((f, i) => {
        const newAct = i === 0 || f.act !== doc.floors[i - 1].act;
        const e = f.enter[seat];
        const x = f.exit[seat] ?? e;
        const ch = f.changes.find((c) => c.seat === seat);
        const where = f.encounter ? name(g, "encounter", f.encounter) : f.event ? name(g, "event", f.event) : "";
        const notes = choiceNotes(f, seat);
        const act = doc.acts.find((a) => a.act === f.act);
        return (
          <div key={i}>
            {newAct && (
              <div className="story-act">
                Act {f.act}
                {act && <span className="faint"> · {name(g, "act", act.id)}</span>}
              </div>
            )}
            <div className={`story-row${i === selected ? " sel" : ""}`} data-action="" onClick={() => onOpen(i)}>
              <span className="sfloor num">{f.floor}</span>
              <span className={`sglyph room-${f.room}`} title={roomName(f.room)}>
                {hasIcon(f.room) ? <Icon name={f.room} size={15} /> : roomGlyph(f.room)}
              </span>
              <span className="swhere">
                <span>{roomName(f.room)}</span>
                {where && <span className="dim"> · {where}</span>}
              </span>
              <span className="shp num">
                {hpInvalid ? (
                  <span className="faint">—</span>
                ) : (
                  <>
                    <span className="minibar">
                      <span style={{ width: `${Math.max(0, Math.min(100, (100 * x.hp) / Math.max(1, x.max_hp)))}%` }} />
                    </span>
                    {x.hp}/{x.max_hp}
                  </>
                )}
              </span>
              <span className="sgold num">{x.gold}g</span>
              <span className="swhat">
                <FightNote f={f} seat={seat} hpInvalid={hpInvalid} />
                {notes.map((n, k) => (
                  <span key={k} className="snote">
                    {n}
                  </span>
                ))}
                {ch && <ChangeChips c={{ ...ch, hp: 0, gold: 0 }} g={g} hpInvalid={hpInvalid} />}
              </span>
            </div>
          </div>
        );
      })}
    </div>
  );
}
