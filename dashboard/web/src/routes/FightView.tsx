import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Link, useNavigate, useParams, useSearchParams } from "react-router";
import { scaleLinear } from "d3-scale";
import { line } from "d3-shape";
import { useRun } from "../api";
import Board from "../components/Board";
import { hpInvalid as hpInvalidOf } from "../derive/augments";
import { UNLIKELY, pct } from "../derive/policy";
import { actionDeltas, actionLabel, allCombats, codeLabel, creatureNames, describeEvents, fightSeries, findCombat, pilesAt, relicsAt } from "../derive/fight";
import { name, roomName } from "../derive/names";
import type { Combat, RunDoc } from "../schema.gen";

/** Your HP and the enemies' total HP before each action; click to jump. */
function HpStrip({ c, seat, index, onSelect, hpInvalid }: { c: Combat; seat: number; index: number; onSelect: (i: number) => void; hpInvalid: boolean }) {
  const ref = useRef<HTMLDivElement>(null);
  const [w, setW] = useState(600);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    setW(el.clientWidth);
    const ro = new ResizeObserver(([e]) => setW(e.contentRect.width));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  const data = useMemo(() => fightSeries(c, seat), [c, seat]);
  const n = data.length;
  const LEFT = 92;
  const H = 30;
  const x = scaleLinear().domain([0, Math.max(1, n - 1)]).range([LEFT, Math.max(LEFT + 10, w - 8)]);
  const rows: { label: string; v: (d: { hp: number; enemyHp: number }) => number; skip?: boolean }[] = [
    { label: "Your HP", v: (d) => d.hp, skip: hpInvalid },
    { label: "Enemy HP", v: (d) => d.enemyHp },
  ];
  const shown = rows.filter((r) => !r.skip);
  const height = shown.length * (H + 8) + 4;
  const pick = (ev: React.MouseEvent<SVGRectElement>) => {
    const r = (ev.currentTarget as SVGRectElement).getBoundingClientRect();
    return Math.min(n - 1, Math.max(0, Math.round(x.invert(ev.clientX - r.left + LEFT))));
  };
  const roundStarts = c.actions.map((a, i) => (i > 0 && a.round !== c.actions[i - 1].round ? i : -1)).filter((i) => i > 0);
  return (
    <div className="hpstrip" ref={ref}>
      <svg width={w} height={height}>
        {roundStarts.length < 80 && roundStarts.map((i) => <line key={i} className="gridline" x1={x(i - 0.5)} x2={x(i - 0.5)} y1={0} y2={height} />)}
        {shown.map((r, k) => {
          const top = 4 + k * (H + 8);
          const max = Math.max(1, ...data.map(r.v));
          const y = scaleLinear().domain([0, max]).range([top + H, top]);
          const ln = line<{ hp: number; enemyHp: number }>()
            .x((_, i) => x(i))
            .y((d) => y(r.v(d)));
          return (
            <g key={r.label}>
              <text className="series-label" x={0} y={top + 10}>
                {r.label}
              </text>
              <text className="tick" x={0} y={top + 24}>
                {r.v(data[index])} / {max}
              </text>
              <line className="gridline" x1={LEFT} x2={w - 8} y1={y(0)} y2={y(0)} />
              <path className="line" d={ln(data) ?? ""} />
              <circle className="dot" cx={x(index)} cy={y(r.v(data[index]))} r={4} />
            </g>
          );
        })}
        <line className="selected" x1={x(index)} x2={x(index)} y1={0} y2={height} />
        <rect x={LEFT} y={0} width={Math.max(0, w - LEFT - 8)} height={height} fill="transparent" style={{ cursor: "pointer" }} onClick={(e) => onSelect(pick(e))} />
      </svg>
    </div>
  );
}

function PilesPanel({ c, index, seat, g, onClose }: { c: Combat; index: number; seat: number; g: RunDoc["glossary"]; onClose: () => void }) {
  const at = pilesAt(c, index, seat);
  return (
    <aside className="drawer" aria-label="Piles">
      <div className="drawer-head">
        <b>Piles</b>
        <span className="dim">{at ? `as of the start of round ${at.round}` : "not recorded"}</span>
        <div style={{ flex: 1 }} />
        <button onClick={onClose}>✕</button>
      </div>
      <div className="drawer-body">
        {at &&
          (["draw", "discard", "exhaust"] as const).map((k) => {
            const entries = Object.entries(at.piles[k]).sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]));
            const total = entries.reduce((s, [, n]) => s + n, 0);
            return (
              <div key={k} style={{ marginBottom: 12 }}>
                <div className="label">
                  {k} pile · {total}
                </div>
                <div className="chips" style={{ marginTop: 4 }}>
                  {entries.map(([id, n]) => (
                    <span key={id} className="chip">
                      {name(g, "card", id)}
                      {n > 1 && <span className="faint num">×{n}</span>}
                    </span>
                  ))}
                  {entries.length === 0 && <span className="dim">empty</span>}
                </div>
              </div>
            );
          })}
        <p className="faint">Pile contents are recorded once per round; the draws and discards in each action say what changed since.</p>
      </div>
    </aside>
  );
}

function Fight({ doc, c, floorIndex }: { doc: RunDoc; c: Combat; floorIndex: number }) {
  const { batch, run } = useParams();
  const navigate = useNavigate();
  const [sp, setSp] = useSearchParams();
  const g = doc.glossary;
  const n = c.actions.length;
  const index = Math.min(n - 1, Math.max(0, Number(sp.get("a") ?? 0) || 0));
  const [piles, setPiles] = useState<number | null>(null);
  const names = useMemo(() => creatureNames(doc, c), [doc, c]);
  const a = c.actions[index];
  const select = useCallback(
    (i: number) => {
      const p = new URLSearchParams(sp);
      p.set("a", String(Math.min(n - 1, Math.max(0, i))));
      setSp(p, { replace: true });
    },
    [sp, setSp, n],
  );
  const runUrl = `/b/${encodeURIComponent(batch!)}/r/${run}?f=${floorIndex}`;
  const fights = useMemo(() => allCombats(doc), [doc]);
  const pos = fights.findIndex((f) => f.combat.idx === c.idx);
  const fightUrl = (k: number) => `/b/${encodeURIComponent(batch!)}/r/${run}/fight/${fights[k].combat.idx}`;

  // Rounds: [first action, last action].
  const rounds = useMemo(() => {
    const out: { round: number; from: number; to: number }[] = [];
    c.actions.forEach((x, i) => {
      const last = out[out.length - 1];
      if (last && last.round === x.round) last.to = i;
      else out.push({ round: x.round, from: i, to: i });
    });
    return out;
  }, [c]);
  const ri = rounds.findIndex((r) => index >= r.from && index <= r.to);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) return;
      if (e.key === "ArrowRight" && e.shiftKey) select(rounds[Math.min(rounds.length - 1, ri + 1)].from);
      else if (e.key === "ArrowLeft" && e.shiftKey) select(rounds[Math.max(0, index === rounds[ri].from ? ri - 1 : ri)].from);
      else if (e.key === "ArrowRight") select(index + 1);
      else if (e.key === "ArrowLeft") select(index - 1);
      else if (e.key === "Escape") piles !== null ? setPiles(null) : navigate(runUrl);
      else return;
      e.preventDefault();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [index, ri, rounds, select, navigate, runUrl, piles]);

  const listRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    listRef.current?.querySelector(".act.sel")?.scrollIntoView({ block: "nearest" });
  }, [index]);

  const seat = a.player;
  const hpInvalid = hpInvalidOf(doc);
  const p0 = c.players[seat];
  const sections = describeEvents(a.events, g, names, actionLabel(a, g, names));
  const roundHp = (r: { from: number; to: number }) => {
    const start = c.actions[r.from].state.players[seat]?.hp ?? 0;
    const next = c.actions[r.to + 1]?.state.players[seat]?.hp ?? c.players[seat].hp_end;
    return next - start;
  };
  return (
    <div className="fight">
      <div className="run-head">
        <Link to={runUrl} className="dim" title="Back to the floor (Esc)">
          ← Floor {doc.floors[floorIndex].floor}
        </Link>
        <span className="title">{c.encounter ? name(g, "encounter", c.encounter) : roomName(c.room)}</span>
        <span className="facts">
          <span className={c.result === "win" ? "" : "bad"}>{c.result === "win" ? "Won" : c.result === "loss" ? "Lost" : "Unfinished"}</span>
          <span>
            <b className="num">{c.rounds}</b> rounds · <b className="num">{n}</b> actions
          </span>
          {!hpInvalid && (
            <span className="num">
              HP {p0.hp_start} → {p0.hp_end}
            </span>
          )}
          <span className="num">
            {p0.damage_dealt} dealt · {p0.damage_taken} taken · {p0.cards_played} cards
          </span>
        </span>
        <span style={{ flex: 1 }} />
        <button disabled={pos <= 0} onClick={() => navigate(fightUrl(pos - 1))}>
          ← Previous fight
        </button>
        <button disabled={pos >= fights.length - 1} onClick={() => navigate(fightUrl(pos + 1))}>
          Next fight →
        </button>
      </div>
      <div className="fight-body">
        <div className="actlist" ref={listRef}>
          {rounds.map((r, k) => {
            const d = roundHp(r);
            return (
              <div key={r.from}>
                <div className={`rhead${k === ri ? " cur" : ""}`} onClick={() => select(r.from)}>
                  <span>Round {r.round}</span>
                  <span className="faint num">
                    {r.to - r.from + 1} {r.to === r.from ? "action" : "actions"} {!hpInvalid && d !== 0 && <span className={d < 0 ? "bad" : "good"}>{d > 0 ? `+${d}` : `−${-d}`} HP</span>}
                  </span>
                </div>
                {k === ri &&
                  c.actions.slice(r.from, r.to + 1).map((x, j) => (
                    <div key={j} className={`act${r.from + j === index ? " sel" : ""}`} onClick={() => select(r.from + j)}>
                      {doc.characters.length > 1 && <span className="seat-badge">P{x.player + 1}</span>} {actionLabel(x, g, names)}
                      {x.policy?.probs && <span className={`act-p num${x.policy.probs[x.taken] < UNLIKELY ? " unlikely" : ""}`}>{pct(x.policy.probs[x.taken])}</span>}
                    </div>
                  ))}
              </div>
            );
          })}
        </div>
        <div className="fight-main">
          <HpStrip c={c} seat={seat} index={index} onSelect={select} hpInvalid={hpInvalid} />
          <div className="step-head">
            <span className="label num">
              Action {index + 1} of {n} · round {a.round} · step {a.step}
            </span>
            {a.policy?.value != null && (
              <span className="num value-est" title="The agent's value estimate before this action">
                value {a.policy.value.toFixed(2)}
              </span>
            )}
            <span style={{ flex: 1 }} />
            <button disabled={index === 0} onClick={() => select(index - 1)} title="Previous action (←, Shift+← for the round)">
              ←
            </button>
            <button disabled={index === n - 1} onClick={() => select(index + 1)} title="Next action (→, Shift+→ for the round)">
              →
            </button>
          </div>
          <div className="label">Before · badges show what this action changes</div>
          <Board a={a} g={g} names={names} onPiles={setPiles} deltas={actionDeltas(c, index)} hpInvalid={hpInvalid} relics={relicsAt(c, index)} />
          <div className="label" style={{ marginTop: 12 }}>
            {a.choice ? `${a.choice.title}${a.choice.prompt ? ` · ${a.choice.prompt}` : ""}` : "Options"}
          </div>
          <div className="chips" style={{ margin: "4px 0 12px" }}>
            {a.legal.map((code, i) => {
              const prob = a.policy?.probs?.[i];
              const unlikely = i === a.taken && prob !== undefined && prob < UNLIKELY;
              return (
                <span key={i} className={`chip${i === a.taken ? " picked" : ""}${unlikely ? " unlikely" : ""}`} title={unlikely ? `The agent gave this only ${pct(prob!)}` : undefined}>
                  {codeLabel(code, a, g, names)}
                  {prob !== undefined && <span className="prob num">{pct(prob)}</span>}
                </span>
              );
            })}
          </div>
          {sections.map((s, k) => (
            <div key={k} className="evsec">
              <div className="label">{k === 0 ? "What it did" : s.title}</div>
              {k === 0 && <div className="evtitle">{s.title}</div>}
              {s.lines.map((l, j) => (
                <div key={j} className={`evline ${l.tone}`}>
                  <span>{l.text}</span>
                  {l.by && <span className="evby">{l.by}</span>}
                </div>
              ))}
              {s.lines.length === 0 && <div className="faint">Nothing.</div>}
            </div>
          ))}
        </div>
      </div>
      {piles !== null && <PilesPanel c={c} index={index} seat={piles} g={g} onClose={() => setPiles(null)} />}
    </div>
  );
}

export default function FightView() {
  const { batch, run, fight } = useParams();
  const q = useRun(batch!, Number(run));
  if (q.error) return <div className="error">{String((q.error as Error).message)}</div>;
  if (!q.data) return <div className="empty">Loading run…</div>;
  const found = findCombat(q.data, Number(fight));
  if (!found) return <div className="empty">This run has no fight {fight}.</div>;
  if (found.combat.actions.length === 0) return <div className="empty">This fight has no recorded actions.</div>;
  return <Fight doc={q.data} c={found.combat} floorIndex={found.floorIndex} />;
}
