import { useMemo, useState } from "react";
import type { RunDoc } from "../schema.gen";
import { history, type What } from "../derive/history";
import { kindClass, name } from "../derive/names";
import { Named } from "./bits";

function counts(ids: string[]): [string, number][] {
  const m = new Map<string, number>();
  for (const id of ids) m.set(id, (m.get(id) ?? 0) + 1);
  return [...m.entries()].sort((a, b) => a[0].localeCompare(b[0]));
}

/** The deck and relics, and when each one changed (and what changed it). */
export default function DeckDrawer({ doc, seat, onSelect, onClose }: { doc: RunDoc; seat: number; onSelect: (i: number) => void; onClose: () => void }) {
  const [tab, setTab] = useState<What>("card");
  const h = useMemo(() => history(doc, seat), [doc, seat]);
  const g = doc.glossary;
  const end = doc.summary.players[seat];
  const final = tab === "card" ? end.deck.map((c) => c.key) : tab === "relic" ? end.relics.map((r) => r.key) : end.potions.filter((p): p is string => !!p);
  const start = tab === "card" ? h.startDeck : tab === "relic" ? h.startRelics : [];
  const byFloor = new Map<number, typeof h.entries>();
  for (const e of h.entries.filter((e) => e.what === tab)) {
    if (!byFloor.has(e.floorIndex)) byFloor.set(e.floorIndex, []);
    byFloor.get(e.floorIndex)!.push(e);
  }
  return (
    <aside className="drawer" aria-label="Deck and relics">
      <div className="drawer-head">
        {(["card", "relic", "potion"] as What[]).map((t) => (
          <button key={t} aria-pressed={tab === t} onClick={() => setTab(t)}>
            {t === "card" ? `Deck (${end.deck.length})` : t === "relic" ? `Relics (${end.relics.length})` : "Potions"}
          </button>
        ))}
        <div style={{ flex: 1 }} />
        <button onClick={onClose} title="Close (Esc)">
          ✕
        </button>
      </div>
      <div className="drawer-body">
        <div className="label">At the end</div>
        <div className="chips" style={{ margin: "4px 0 10px" }}>
          {counts(final).map(([id, n]) => (
            <span key={id} className={`chip ${kindClass(g, tab, id)}`}>
              <Named g={g} kind={tab} id={id} />
              {n > 1 && <span className="faint num">×{n}</span>}
            </span>
          ))}
          {final.length === 0 && <span className="dim">none</span>}
        </div>
        {start.length > 0 && (
          <>
            <div className="label">At the start</div>
            <div className="dim" style={{ margin: "4px 0 6px" }}>
              {counts(start)
                .map(([id, n]) => `${name(g, tab, id)}${n > 1 ? ` ×${n}` : ""}`)
                .join(", ")}
            </div>
          </>
        )}
        {[...byFloor.entries()].map(([fi, es]) => (
          <div key={fi} className="hist-floor">
            <div className="label" onClick={() => onSelect(fi)} title="Show this floor">
              Floor {doc.floors[fi].floor}
            </div>
            {es.map((e, i) => (
              <div key={i} className="hist-row">
                <span className={`sign ${e.how === "add" ? "good" : e.how === "remove" ? "bad" : ""}`}>{e.how === "add" ? "+" : e.how === "remove" ? "−" : "↑"}</span>
                <Named g={g} kind={e.what} id={e.id} />
                <span className="via">
                  {e.via} · {e.where}
                </span>
              </div>
            ))}
          </div>
        ))}
        {byFloor.size === 0 && <div className="dim">No changes over the run.</div>}
      </div>
    </aside>
  );
}
