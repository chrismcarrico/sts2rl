import { useMemo } from "react";
import { Link, Navigate, useNavigate, useParams, useSearchParams } from "react-router";
import { type BatchInfo, type RunRow, type RunsQuery, useBatches, useRuns } from "../api";
import { humanize, roomName } from "../derive/names";
import Stats, { VIEWS } from "./Stats";

function age(unix: number): string {
  const s = Date.now() / 1000 - unix;
  if (s < 90) return "just now";
  if (s < 3600) return `${Math.round(s / 60)} min ago`;
  if (s < 86400) return `${Math.round(s / 3600)} h ago`;
  return new Date(unix * 1000).toLocaleDateString();
}

function BatchRail({ batches, active }: { batches: BatchInfo[]; active?: string }) {
  return (
    <aside className="rail">
      <div className="label">Batches</div>
      {batches.map((b) => (
        <Link key={b.name} to={`/b/${encodeURIComponent(b.name)}`} className={`batch${b.name === active ? " active" : ""}`}>
          <div className="name">
            {!b.manifest.status.finished && <span className="live-dot" title="Still recording" />}
            {b.name}
          </div>
          <div className="meta">
            {b.runs} runs · {b.manifest.policy} · {b.manifest.spec.players}p · {age(b.updated)}
            {!b.supported && <span className="tag warn" style={{ marginLeft: 6 }}>old schema</span>}
          </div>
        </Link>
      ))}
    </aside>
  );
}

type Col = { key: keyof RunRow | "death"; label: string; right?: boolean; sort?: string; render: (r: RunRow) => React.ReactNode };

const COLS: Col[] = [
  { key: "run_id", label: "Run", right: true, sort: "run_id", render: (r) => r.run_id },
  { key: "seed", label: "Seed", sort: "seed", render: (r) => <span className="mono">{r.seed}</span> },
  { key: "characters", label: "Characters", render: (r) => r.characters.map(humanize).join(", ") },
  {
    key: "policy",
    label: "Policy",
    sort: "policy",
    render: (r) => (
      <>
        {r.policy}
        {r.tanky && <span className="tag" style={{ marginLeft: 6 }} title="Huge HP pool: HP numbers are not comparable">tanky</span>}
      </>
    ),
  },
  { key: "ascension", label: "Asc", right: true, sort: "ascension", render: (r) => r.ascension },
  {
    key: "outcome",
    label: "Outcome",
    sort: "outcome",
    render: (r) => (
      <>
        <span className={`outcome ${r.outcome}`}>{r.outcome}</span>
        {r.unported > 0 && <span className="tag warn" style={{ marginLeft: 6 }} title="Met content the simulator has not ported">unported</span>}
      </>
    ),
  },
  { key: "floor", label: "Floor", right: true, sort: "floor", render: (r) => r.floor },
  { key: "act", label: "Act", right: true, sort: "act", render: (r) => r.act },
  { key: "combats_won", label: "Fights won", right: true, sort: "combats_won", render: (r) => `${r.combats_won}/${r.combats}` },
  { key: "elites_slain", label: "Elites", right: true, sort: "elites_slain", render: (r) => r.elites_slain },
  {
    key: "death",
    label: "Ended at",
    sort: "death_floor",
    render: (r) =>
      r.death_floor == null ? (
        <span className="faint">—</span>
      ) : (
        <>
          <span className="num">F{r.death_floor}</span>{" "}
          <span className="dim">{r.death_name ?? (r.death_encounter ? humanize(r.death_encounter) : r.death_event ? humanize(r.death_event) : roomName(r.death_room ?? ""))}</span>
        </>
      ),
  },
  { key: "hp", label: "HP", right: true, sort: "hp", render: (r) => (r.tanky ? <span className="faint">—</span> : `${r.hp}/${r.max_hp}`) },
  { key: "deck_size", label: "Deck", right: true, sort: "deck_size", render: (r) => r.deck_size },
  { key: "relics", label: "Relics", right: true, sort: "relics", render: (r) => r.relics },
  { key: "steps", label: "Steps", right: true, sort: "steps", render: (r) => r.steps.toLocaleString() },
];

function Select({ label, value, options, onChange }: { label: string; value: string; options: (string | number)[]; onChange: (v: string) => void }) {
  return (
    <label className="dim">
      {label}{" "}
      <select value={value} onChange={(e) => onChange(e.target.value)}>
        <option value="">all</option>
        {options.map((o) => (
          <option key={o} value={String(o)}>
            {typeof o === "string" ? humanize(o) : o}
          </option>
        ))}
      </select>
    </label>
  );
}

function RunsTable({ batch }: { batch: BatchInfo }) {
  const [sp, setSp] = useSearchParams();
  const navigate = useNavigate();
  const q: RunsQuery = {
    outcome: sp.get("outcome") ?? undefined,
    character: sp.get("character") ?? undefined,
    policy: sp.get("policy") ?? undefined,
    ascension: sp.get("ascension") ?? undefined,
    seed: sp.get("seed") ?? undefined,
    sort: sp.get("sort") ?? "run_id",
    desc: sp.get("desc") === "1",
  };
  const runs = useRuns(batch.name, q);
  const set = (k: string, v: string | undefined) => {
    const n = new URLSearchParams(sp);
    if (v) n.set(k, v);
    else n.delete(k);
    setSp(n, { replace: true });
  };
  const sortBy = (col: string) => {
    const n = new URLSearchParams(sp);
    if (q.sort === col) n.set("desc", q.desc ? "0" : "1");
    else {
      n.set("sort", col);
      n.set("desc", col === "run_id" || col === "seed" ? "0" : "1");
    }
    setSp(n, { replace: true });
  };
  const rows = runs.data?.runs ?? [];
  const stats = useMemo(() => {
    const n = rows.length || 1;
    const wins = rows.filter((r) => r.outcome === "victory").length;
    const floor = rows.reduce((a, r) => a + r.floor, 0) / n;
    return { wins, winRate: (100 * wins) / n, floor };
  }, [rows]);
  const f = runs.data?.facets;
  return (
    <>
      <div className="runs-head" style={{ paddingTop: 10 }}>
        <div className="filters">
          <Select label="Outcome" value={q.outcome ?? ""} options={f?.outcome ?? []} onChange={(v) => set("outcome", v)} />
          <Select label="Character" value={q.character ?? ""} options={f?.character ?? []} onChange={(v) => set("character", v)} />
          <Select label="Policy" value={q.policy ?? ""} options={f?.policy ?? []} onChange={(v) => set("policy", v)} />
          <Select label="Ascension" value={q.ascension ?? ""} options={f?.ascension ?? []} onChange={(v) => set("ascension", v)} />
          <input placeholder="Seed" value={q.seed ?? ""} onChange={(e) => set("seed", e.target.value)} style={{ width: 120 }} />
        </div>
        {runs.data && (
          <div className="stats">
            <span>
              <b className="num">{runs.data.total.toLocaleString()}</b> {runs.data.total === runs.data.count ? "runs" : `of ${runs.data.count.toLocaleString()} runs`}
            </span>
            <span>
              <b className="num">{stats.wins}</b> wins ({stats.winRate.toFixed(1)}%)
            </span>
            <span>
              avg floor <b className="num">{stats.floor.toFixed(1)}</b>
            </span>
          </div>
        )}
      </div>
      {runs.error && <div className="error">{String((runs.error as Error).message)}</div>}
      <div className="table-wrap">
        <table className="grid">
          <thead>
            <tr>
              {COLS.map((c) => (
                <th
                  key={c.key}
                  className={c.right ? "r" : ""}
                  aria-sort={c.sort && q.sort === c.sort ? (q.desc ? "descending" : "ascending") : undefined}
                  onClick={() => c.sort && sortBy(c.sort)}
                >
                  {c.label}
                  {c.sort && q.sort === c.sort ? (q.desc ? " ↓" : " ↑") : ""}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={r.run_id} onClick={() => navigate(`/b/${encodeURIComponent(batch.name)}/r/${r.run_id}`)}>
                {COLS.map((c) => (
                  <td key={c.key} className={c.right ? "r" : ""}>
                    {c.render(r)}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
        {runs.data && rows.length === 0 && <div className="empty">No runs match.</div>}
      </div>
    </>
  );
}

function BatchHead({ batch, view }: { batch: BatchInfo; view?: string }) {
  const m = batch.manifest;
  const base = `/b/${encodeURIComponent(batch.name)}`;
  return (
    <div className="runs-head" style={{ paddingBottom: 0 }}>
      <h1>
        {batch.name}{" "}
        {!m.status.finished && (
          <span className="tag" style={{ verticalAlign: "middle" }}>
            <span className="live-dot" /> recording
          </span>
        )}
      </h1>
      <div className="dim">
        {m.policy} policy · {m.spec.players} player{m.spec.players > 1 ? "s" : ""} · {m.spec.characters.map(humanize).join(", ")} · ascension{" "}
        {m.spec.ascensions.join(", ")} · {new Date(m.created_unix * 1000).toLocaleString()}
        {m.git_sha && <> · <span className="mono">{m.git_sha}</span></>}
        {m.status.crashed.length > 0 && <span className="warn"> · {m.status.crashed.length} runs crashed</span>}
      </div>
      <nav className="tabs">
        <Link to={base} className={!view ? "on" : ""}>
          Runs <span className="faint num">{batch.runs}</span>
        </Link>
        {VIEWS.map((v) => (
          <Link key={v.key} to={`${base}/stats/${v.key}`} className={view === v.key ? "on" : ""}>
            {v.label}
          </Link>
        ))}
      </nav>
    </div>
  );
}

export default function Home() {
  const { batch, view } = useParams();
  const batches = useBatches();
  if (batches.error) return <div className="error">Can't reach the server: {String((batches.error as Error).message)}</div>;
  if (!batches.data) return <div className="empty">Loading…</div>;
  const list = batches.data.batches;
  if (list.length === 0)
    return (
      <div className="empty">
        No batches in <span className="mono">{batches.data.logdir}</span>. Record some with <span className="mono">sts2-runlog run</span>.
      </div>
    );
  if (!batch) {
    const newest = [...list].sort((a, b) => b.updated - a.updated)[0];
    return <Navigate to={`/b/${encodeURIComponent(newest.name)}`} replace />;
  }
  const current = list.find((b) => b.name === batch);
  return (
    <div className="home">
      <BatchRail batches={list} active={batch} />
      {current ? (
        current.supported ? (
          <section className="runs">
            <BatchHead batch={current} view={view} />
            {view ? <Stats batch={current.name} view={view} /> : <RunsTable batch={current} />}
          </section>
        ) : (
          <div className="error">This batch uses run-log schema {current.manifest.schema_version}; record it again with the current sts2-runlog.</div>
        )
      ) : (
        <div className="empty">No batch named {batch}.</div>
      )}
    </div>
  );
}
