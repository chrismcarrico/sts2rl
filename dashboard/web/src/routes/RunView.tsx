import { useCallback, useEffect, useMemo } from "react";
import { useParams, useSearchParams } from "react-router";
import { useRun } from "../api";
import DeckDrawer from "../components/DeckDrawer";
import FloorPanel from "../components/FloorPanel";
import MapView from "../components/MapView";
import Timeline from "../components/Timeline";
import { humanize, name, roomName } from "../derive/names";
import { timeline } from "../derive/timeline";
import type { RunDoc } from "../schema.gen";

function Header({ doc, seat, setSeat, onDeck }: { doc: RunDoc; seat: number; setSeat: (s: number) => void; onDeck: () => void }) {
  const s = doc.summary;
  const g = doc.glossary;
  const d = s.death;
  const cause = d ? (d.encounter ? name(g, "encounter", d.encounter) : d.event ? name(g, "event", d.event) : roomName(d.room)) : null;
  return (
    <div className="run-head">
      <span className="title">
        {doc.characters.map((c) => name(g, "character", c)).join(" + ")} · <span className={`outcome ${s.outcome}`}>{s.outcome}</span>
        {d && (
          <span className="dim" style={{ fontWeight: 400 }}>
            {" "}
            on floor {d.floor} to {cause}
          </span>
        )}
      </span>
      <span className="facts">
        <span>
          floor <b className="num">{s.floor}</b> · act <b className="num">{s.act}</b>
        </span>
        <span>
          fights <b className="num">{s.combats_won}/{s.combats}</b> · elites <b className="num">{s.elites_slain}</b> · bosses <b className="num">{s.bosses_slain}</b>
        </span>
        <span>
          seed <span className="mono">{doc.seed}</span> · asc {doc.ascension} · {doc.policy.name}
        </span>
        <span className="num">{s.steps.toLocaleString()} steps</span>
        {doc.policy.tanky && <span className="tag warn" title="Player HP was raised to a huge pool: HP numbers are not comparable">tanky HP pool</span>}
        {(s.unported?.length ?? 0) > 0 && (
          <span className="tag warn" title={s.unported!.join(", ")}>
            {s.unported!.length} unported
          </span>
        )}
      </span>
      <span style={{ flex: 1 }} />
      {doc.characters.length > 1 &&
        doc.characters.map((c, i) => (
          <button key={i} aria-pressed={seat === i} onClick={() => setSeat(i)}>
            P{i + 1} {humanize(c)}
          </button>
        ))}
      <button onClick={onDeck} title="Deck and relics (D)">
        Deck & relics
      </button>
    </div>
  );
}

function Run({ doc }: { doc: RunDoc }) {
  const [sp, setSp] = useSearchParams();
  const n = doc.floors.length;
  const index = Math.min(n - 1, Math.max(0, Number(sp.get("f") ?? 0) || 0));
  const seat = Math.min(doc.characters.length - 1, Number(sp.get("seat") ?? 0) || 0);
  const deck = sp.get("deck") === "1";
  const update = useCallback(
    (k: string, v: number) => {
      const p = new URLSearchParams(sp);
      p.set(k, String(v));
      setSp(p, { replace: true });
    },
    [sp, setSp],
  );
  const setDeck = useCallback(
    (open: boolean) => {
      const p = new URLSearchParams(sp);
      if (open) p.set("deck", "1");
      else p.delete("deck");
      setSp(p, { replace: true });
    },
    [sp, setSp],
  );
  const select = useCallback((i: number) => update("f", Math.min(n - 1, Math.max(0, i))), [update, n]);
  const act = doc.floors[index]?.act ?? 1;
  const map = doc.acts.find((a) => a.act === act);
  const points = useMemo(() => timeline(doc, seat), [doc, seat]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) return;
      if (e.key === "ArrowRight") select(index + 1);
      else if (e.key === "ArrowLeft") select(index - 1);
      else if (e.key === "d" || e.key === "D") setDeck(!deck);
      else if (e.key === "Escape") setDeck(false);
      else return;
      e.preventDefault();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [index, select, deck, setDeck]);

  const firstOfAct = (a: number) => doc.floors.findIndex((f) => f.act === a);
  return (
    <div className="run">
      <Header doc={doc} seat={seat} setSeat={(s) => update("seat", s)} onDeck={() => setDeck(!deck)} />
      <div className="run-body">
        <div className="map-col">
          <div className="act-tabs">
            {doc.acts.map((a) => (
              <button key={a.act} aria-pressed={a.act === act} onClick={() => select(firstOfAct(a.act))} disabled={firstOfAct(a.act) < 0}>
                Act {a.act} <span className="faint">{name(doc.glossary, "act", a.id)}</span>
              </button>
            ))}
          </div>
          <div className="map-scroll">{map ? <MapView act={map} floors={doc.floors} selected={index} onSelect={select} /> : <div className="dim">No map.</div>}</div>
        </div>
        <div className="floor-col">
          <FloorPanel doc={doc} index={index} seat={seat} onSelect={select} />
        </div>
      </div>
      <Timeline points={points} selected={index} onSelect={select} tanky={!!doc.policy.tanky} />
      {deck && <DeckDrawer doc={doc} seat={seat} onSelect={select} onClose={() => setDeck(false)} />}
    </div>
  );
}

export default function RunView() {
  const { batch, run } = useParams();
  const q = useRun(batch!, Number(run));
  if (q.error) return <div className="error">{String((q.error as Error).message)}</div>;
  if (!q.data) return <div className="empty">Loading run…</div>;
  return <Run doc={q.data} />;
}
