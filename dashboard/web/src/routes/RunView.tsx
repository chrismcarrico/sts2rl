import { useCallback, useEffect, useMemo } from "react";
import { useNavigate, useParams, useSearchParams } from "react-router";
import { useRun, useRuns } from "../api";
import StoryView from "../components/StoryView";
import { augmentLabel, hpInvalid } from "../derive/augments";
import { indexPolicy } from "../derive/policy";
import DeckDrawer from "../components/DeckDrawer";
import FloorPanel from "../components/FloorPanel";
import MapView from "../components/MapView";
import Timeline from "../components/Timeline";
import { humanize, name, roomName } from "../derive/names";
import { timeline } from "../derive/timeline";
import type { RunDoc } from "../schema.gen";

function Header({
  doc,
  seat,
  setSeat,
  onDeck,
  story,
  setStory,
  prev,
  next,
}: {
  doc: RunDoc;
  seat: number;
  setSeat: (s: number) => void;
  onDeck: () => void;
  story: boolean;
  setStory: (v: boolean) => void;
  prev?: () => void;
  next?: () => void;
}) {
  const s = doc.summary;
  const g = doc.glossary;
  const d = s.death;
  const cause = d ? (d.encounter ? name(g, "encounter", d.encounter) : d.event ? name(g, "event", d.event) : roomName(d.room)) : null;
  return (
    <div className="run-head two-row">
      <div className="rh-top">
        <span className="title">
          {doc.characters.map((c) => name(g, "character", c)).join(" + ")} · <span className={`outcome ${s.outcome}`}>{s.outcome}</span>
          {d && (
            <span className="dim" style={{ fontWeight: 400 }}>
              {" "}
              on floor {d.floor} to {cause}
            </span>
          )}
        </span>
        <span style={{ flex: 1 }} />
        <span className="modeswitch">
          <button aria-pressed={!story} onClick={() => setStory(false)} title="Map and floor">
            Map
          </button>
          <button aria-pressed={story} onClick={() => setStory(true)} title="One line per floor (S)">
            Story
          </button>
        </span>
        {doc.characters.length > 1 &&
          doc.characters.map((c, i) => (
            <button key={i} aria-pressed={seat === i} onClick={() => setSeat(i)}>
              P{i + 1} {humanize(c)}
            </button>
          ))}
        <button onClick={onDeck} title="Deck and relics (D)">
          Deck & relics
        </button>
        <span style={{ display: "inline-flex", gap: 4 }}>
          <button disabled={!prev} onClick={prev} title="Previous run ([)" aria-label="Previous run">
            ‹ run
          </button>
          <button disabled={!next} onClick={next} title="Next run (])" aria-label="Next run">
            run ›
          </button>
        </span>
      </div>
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
        {doc.policy.kind === "agent" && (
          <span className="tag agent" title={doc.policy.details ? JSON.stringify(doc.policy.details, null, 1) : "a trained agent"}>
            agent{(doc.policy.details as { greedy?: boolean } | undefined)?.greedy ? " · greedy" : ""}
          </span>
        )}
        <span className="num">{s.steps.toLocaleString()} steps</span>
        {(doc.augments ?? []).map((a) => (
          <span key={a.name} className="tag warn" title={`Augment: a test setting, not part of the game${a.affects?.length ? `; makes ${a.affects.join(", ")} incomparable` : ""}`}>
            * {augmentLabel(a)}
          </span>
        ))}
        {(s.unported?.length ?? 0) > 0 && (
          <span className="tag warn" title={s.unported!.join(", ")}>
            {s.unported!.length} unported
          </span>
        )}
      </span>
    </div>
  );
}

function Run({ doc }: { doc: RunDoc }) {
  indexPolicy(doc);
  const [sp, setSp] = useSearchParams();
  const navigate = useNavigate();
  const { batch } = useParams();
  // Neighbouring runs of the batch, by id.
  const ids = (useRuns(batch, { sort: "run_id" }).data?.runs ?? []).map((r) => r.run_id);
  const at = ids.indexOf(doc.run_id);
  const goRun = (k: number) => {
    const p = new URLSearchParams();
    if (story) p.set("mode", "story");
    navigate(`/b/${encodeURIComponent(batch!)}/r/${ids[k]}?${p}`);
  };
  const prev = at > 0 ? () => goRun(at - 1) : undefined;
  const next = at >= 0 && at < ids.length - 1 ? () => goRun(at + 1) : undefined;
  const story = sp.get("mode") === "story";
  const setStory = (v: boolean) => {
    const p = new URLSearchParams(sp);
    if (v) p.set("mode", "story");
    else p.delete("mode");
    setSp(p, { replace: true });
  };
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
      else if (e.key === "s" || e.key === "S") setStory(!story);
      else if (e.key === "[" && prev) prev();
      else if (e.key === "]" && next) next();
      else if (e.key === "Escape") setDeck(false);
      else return;
      e.preventDefault();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [index, select, deck, setDeck, story, prev, next]);

  const firstOfAct = (a: number) => doc.floors.findIndex((f) => f.act === a);
  return (
    <div className="run">
      <Header doc={doc} seat={seat} setSeat={(s) => update("seat", s)} onDeck={() => setDeck(!deck)} story={story} setStory={setStory} prev={prev} next={next} />
      {story ? (
        <div style={{ overflow: "auto", minHeight: 0 }}>
          <StoryView
            doc={doc}
            seat={seat}
            selected={index}
            onOpen={(i) => {
              const p = new URLSearchParams(sp);
              p.delete("mode");
              p.set("f", String(i));
              setSp(p, { replace: true });
            }}
          />
        </div>
      ) : (
      <div className={`run-body${doc.acts.length ? "" : " no-map"}`}>
        {doc.acts.length > 0 && (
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
        )}
        <div className="floor-col">
          <FloorPanel doc={doc} index={index} seat={seat} onSelect={select} />
        </div>
      </div>
      )}
      {/* Per-floor charts need more than one floor (a staged fight has one). */}
      {doc.floors.length > 1 && <Timeline points={points} selected={index} onSelect={select} hpInvalid={hpInvalid(doc)} />}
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
