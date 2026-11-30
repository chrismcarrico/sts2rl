import { useMemo, useState } from "react";
import { Link, useSearchParams } from "react-router";
import { type StatsFilter, useBatches, useCompare, useStats } from "../api";
import { Delta, MIN_N, num, pct, Rate } from "../components/rates";
import SortTable, { type Column } from "../components/SortTable";
import { joinRows, type Pair, rateDiff, type RateDiff } from "../derive/compare";
import { differs } from "../derive/interval";
import { humanize, roomName } from "../derive/names";
import { type CardRow, type FightRow, Loading, NameCell, type Overview, type RelicRow } from "./Stats";
import { type AgentData, type KindRow, kindName } from "./AgentStats";

export const COMPARE_VIEWS = [
  { key: "overview", label: "Overview" },
  { key: "cards", label: "Cards" },
  { key: "relics", label: "Relics" },
  { key: "fights", label: "Fights" },
  { key: "agent", label: "Agent" },
];

type Q = { a: string; b: string; f: StatsFilter };

/** A, B and the difference, as three cells' worth of content. */
function DiffCells({ r, n = "" }: { r: RateDiff; n?: string }) {
  return (
    <>
      <td className="r">{r.a == null ? <span className="faint">—</span> : <Rate v={r.a} n={r.na} />}</td>
      <td className="r">{r.b == null ? <span className="faint">—</span> : <Rate v={r.b} n={r.nb} />}</td>
      <td className="r" title={n}>
        {r.d == null ? <span className="faint">—</span> : <Delta d={r.d} real={r.real} />}
      </td>
    </>
  );
}

/** Rate columns for A, B and B − A, sortable; the difference sorts by its size. */
function rateCols<T>(key: string, label: string, f: (p: Pair<T>) => RateDiff): Column<Pair<T>>[] {
  return [
    { key: `${key}_a`, label: `${label} A`, right: true, value: (p) => f(p).a, render: (p) => (f(p).a == null ? <span className="faint">—</span> : <Rate v={f(p).a} n={f(p).na} />) },
    { key: `${key}_b`, label: `${label} B`, right: true, value: (p) => f(p).b, render: (p) => (f(p).b == null ? <span className="faint">—</span> : <Rate v={f(p).b} n={f(p).nb} />) },
    {
      key: `${key}_d`,
      label: "Δ",
      title: `B − A in points; coloured when beyond chance (95%)`,
      right: true,
      value: (p) => {
        const r = f(p);
        return r.d == null ? null : (r.real ? 10 : 0) + Math.abs(r.d);
      },
      render: (p) => {
        const r = f(p);
        return r.d == null ? <span className="faint">—</span> : <Delta d={r.d} real={r.real} />;
      },
    },
  ];
}

function useBoth<T>(q: Q, view: string) {
  return useCompare<T>(q.a, q.b, view, q.f);
}

function Heads({ a, b }: { a: string; b: string }) {
  return (
    <p className="note">
      <b>A</b> {a} · <b>B</b> {b}. Δ is B − A in points, coloured only when it is beyond chance (95%); bars carry their 95% interval.
    </p>
  );
}

// ------------------------------------------------------------------ overview

const BIN = 5;

function OverviewCompare({ q }: { q: Q }) {
  const r = useBoth<Overview>(q, "overview");
  if (!r.data) return <Loading q={r} />;
  const { a, b } = r.data;
  const ba = a.baseline;
  const bb = b.baseline;
  // Where runs ended (not won), in bins of floors, as a share of the player-runs.
  const top = Math.max(...a.floors.map((x) => x.floor), ...b.floors.map((x) => x.floor), 1);
  const bins = Array.from({ length: Math.ceil(top / BIN) }, (_, i) => i * BIN + 1);
  const ended = (fl: Overview["floors"], lo: number) => fl.filter((x) => x.floor >= lo && x.floor < lo + BIN).reduce((s, x) => s + x.ended, 0);
  const share = (k: number, n: number) => (n ? k / n : null);
  const diff = (ka: number, na: number, kb: number, nb: number): RateDiff => {
    const pa = share(ka, na);
    const pb = share(kb, nb);
    const d = pa != null && pb != null ? pb - pa : null;
    return { a: pa, b: pb, na, nb, d, real: d != null && differs(pa!, na, pb!, nb) };
  };
  // Encounters that ended runs: deaths per player-run.
  const killers = joinRows(
    a.killers.map((k) => ({ ...k, id: k.encounter ?? k.room })),
    b.killers.map((k) => ({ ...k, id: k.encounter ?? k.room })),
  );
  return (
    <>
      <Heads a={a.batch} b={b.batch} />
      <div className="grid2">
        <div className="card-block">
          <h3>Results</h3>
          <table className="grid">
            <thead>
              <tr>
                <th />
                <th className="r">A</th>
                <th className="r">B</th>
                <th className="r">Δ</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td>Player-runs</td>
                <td className="r num">{ba.n}</td>
                <td className="r num">{bb.n}</td>
                <td />
              </tr>
              <tr>
                <td>Win rate</td>
                <DiffCells r={diff(Math.round((ba.win_rate ?? 0) * ba.n), ba.n, Math.round((bb.win_rate ?? 0) * bb.n), bb.n)} />
              </tr>
              <tr>
                <td>Average floor</td>
                <td className="r num">{num(ba.avg_floor)}</td>
                <td className="r num">{num(bb.avg_floor)}</td>
                <td className="r num">{ba.avg_floor != null && bb.avg_floor != null ? `${bb.avg_floor - ba.avg_floor >= 0 ? "+" : "−"}${Math.abs(bb.avg_floor - ba.avg_floor).toFixed(1)}` : ""}</td>
              </tr>
            </tbody>
          </table>
          {(ba.augmented_excluded > 0 || bb.augmented_excluded > 0) && (
            <p className="faint">
              Augmented player-runs left out: A {ba.augmented_excluded}, B {bb.augmented_excluded}.
            </p>
          )}
        </div>
        <div className="card-block">
          <h3>Where runs ended</h3>
          <table className="grid">
            <thead>
              <tr>
                <th>Floors</th>
                <th className="r">A</th>
                <th className="r">B</th>
                <th className="r">Δ</th>
              </tr>
            </thead>
            <tbody>
              {bins.map((lo) => {
                const ka = ended(a.floors, lo);
                const kb = ended(b.floors, lo);
                if (!ka && !kb) return null;
                return (
                  <tr key={lo}>
                    <td className="num">
                      {lo}–{lo + BIN - 1}
                    </td>
                    <DiffCells r={diff(ka, ba.n, kb, bb.n)} />
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
        <div className="card-block">
          <h3>What ended runs</h3>
          <table className="grid">
            <thead>
              <tr>
                <th>Fight</th>
                <th className="r" title="Deaths per player-run">
                  A
                </th>
                <th className="r">B</th>
                <th className="r">Δ</th>
              </tr>
            </thead>
            <tbody>
              {killers.map((k) => {
                const x = k.a ?? k.b!;
                return (
                  <tr key={k.id}>
                    <td>
                      {x.name ?? (x.encounter ? humanize(x.encounter) : roomName(x.room))} <span className="faint">act {x.act}</span>
                    </td>
                    <DiffCells r={diff(k.a?.deaths ?? 0, ba.n, k.b?.deaths ?? 0, bb.n)} />
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </div>
    </>
  );
}

// ------------------------------------------------------------------ cards, relics, fights

function Filtered<T extends { id: string | null; name: string | null }>({
  rows,
  cols,
  initial,
  differsOn,
}: {
  rows: Pair<T>[];
  cols: Column<Pair<T>>[];
  initial: { key: string; desc: boolean };
  differsOn: (p: Pair<T>) => boolean;
}) {
  const [search, setSearch] = useState("");
  const [only, setOnly] = useState(false);
  const shown = rows.filter((p) => {
    const x = p.a ?? p.b!;
    if (search && !`${x.name ?? ""} ${x.id ?? ""}`.toLowerCase().includes(search.toLowerCase())) return false;
    return !only || differsOn(p);
  });
  return (
    <>
      <div className="filters" style={{ marginBottom: 8 }}>
        <input placeholder="Search" value={search} onChange={(e) => setSearch(e.target.value)} style={{ width: 180 }} />
        <label className="dim">
          <input type="checkbox" checked={only} onChange={(e) => setOnly(e.target.checked)} /> only differences beyond chance (
          {rows.filter(differsOn).length})
        </label>
      </div>
      <SortTable rows={shown} cols={cols} initial={initial} rowKey={(p) => p.id} />
    </>
  );
}

function CardsCompare({ q, kind }: { q: Q; kind: "cards" | "relics" }) {
  const r = useBoth<{ rows: (CardRow | RelicRow)[] }>(q, kind);
  const rows = useMemo(() => (r.data ? joinRows(r.data.a.rows, r.data.b.rows) : []), [r.data]);
  if (!r.data) return <Loading q={r} />;
  const { a, b } = r.data;
  const pick = (p: Pair<CardRow | RelicRow>) => rateDiff(p, (x) => x.pick_rate, (x) => x.offered);
  const win = (p: Pair<CardRow | RelicRow>) => rateDiff(p, (x) => x.win_with, (x) => x.runs_with);
  const cols: Column<Pair<CardRow | RelicRow>>[] = [
    {
      key: "name",
      label: kind === "cards" ? "Card" : "Relic",
      value: (p) => (p.a ?? p.b)!.name ?? p.id,
      render: (p) => {
        const x = (p.a ?? p.b)!;
        return <NameCell name={x.name} id={p.id} sub={x.rarity} text={x.text} />;
      },
    },
    { key: "offered", label: "Offered A/B", right: true, value: (p) => (p.a?.offered ?? 0) + (p.b?.offered ?? 0), render: (p) => `${p.a?.offered ?? 0}/${p.b?.offered ?? 0}` },
    ...rateCols("pick", "Pick", pick),
    ...rateCols("win", "Win with", win),
  ];
  return (
    <>
      <Heads a={a.batch} b={b.batch} />
      <p className="note">
        Win rate with: of the player-runs that ended with it. A's selection wins {pct(a.baseline.win_rate, 1)}, B's {pct(b.baseline.win_rate, 1)}; a
        difference "with" a card partly repeats that.
      </p>
      <Filtered rows={rows} cols={cols} initial={{ key: "pick_d", desc: true }} differsOn={(p) => pick(p).real || win(p).real} />
    </>
  );
}

function FightsCompare({ q }: { q: Q }) {
  const r = useBoth<{ rows: FightRow[] }>(q, "fights");
  // Fights without an encounter are named by their room.
  const keyed = (rs: FightRow[]) => rs.map((x) => ({ ...x, id: x.id ?? `room:${x.room}` }));
  const rows = useMemo(() => (r.data ? joinRows(keyed(r.data.a.rows), keyed(r.data.b.rows)) : []), [r.data]);
  if (!r.data) return <Loading q={r} />;
  const { a, b } = r.data;
  const death = (p: Pair<FightRow>) => rateDiff(p, (x) => x.loss_rate, (x) => x.fights);
  const cols: Column<Pair<FightRow>>[] = [
    {
      key: "name",
      label: "Encounter",
      value: (p) => (p.a ?? p.b)!.name ?? p.id,
      render: (p) => {
        const x = (p.a ?? p.b)!;
        return (
          <>
            {x.name ?? (x.id && !x.id.startsWith("room:") ? humanize(x.id) : roomName(x.room))} <span className="faint">act {x.act}</span>
          </>
        );
      },
    },
    { key: "fights", label: "Fights A/B", right: true, value: (p) => (p.a?.fights ?? 0) + (p.b?.fights ?? 0), render: (p) => `${p.a?.fights ?? 0}/${p.b?.fights ?? 0}` },
    ...rateCols("death", "Death rate", death),
    {
      key: "rounds",
      label: "Rounds A/B",
      right: true,
      value: (p) => (p.b?.rounds ?? 0) - (p.a?.rounds ?? 0),
      render: (p) => (
        <span className={(p.a?.fights ?? 0) < MIN_N || (p.b?.fights ?? 0) < MIN_N ? "lown" : ""}>
          {num(p.a?.rounds)} / {num(p.b?.rounds)}
        </span>
      ),
    },
  ];
  return (
    <>
      <Heads a={a.batch} b={b.batch} />
      <Filtered rows={rows} cols={cols} initial={{ key: "death_d", desc: true }} differsOn={(p) => death(p).real} />
    </>
  );
}

function AgentCompare({ q }: { q: Q }) {
  const r = useBoth<AgentData>(q, "agent");
  const keyed = (rs: KindRow[]) => rs.map((x) => ({ ...x, id: `${x.place}:${x.kind}`, name: kindName(x) }));
  const rows = useMemo(() => (r.data ? joinRows(keyed(r.data.a.by_kind), keyed(r.data.b.by_kind)) : []), [r.data]);
  if (!r.data) return <Loading q={r} />;
  const { a, b } = r.data;
  if (!a.steps && !b.steps) return <div className="empty">Neither batch has agent steps (probabilities recorded with the runs).</div>;
  type K = ReturnType<typeof keyed>[number];
  const top = (p: Pair<K>) => rateDiff(p, (x) => x.top_rate, (x) => x.n);
  const unlikely = (p: Pair<K>) => rateDiff(p, (x) => x.unlikely_rate, (x) => x.n);
  const cols: Column<Pair<K>>[] = [
    { key: "name", label: "Decision", value: (p) => (p.a ?? p.b)!.name, render: (p) => (p.a ?? p.b)!.name },
    { key: "n", label: "Steps A/B", right: true, value: (p) => (p.a?.n ?? 0) + (p.b?.n ?? 0), render: (p) => `${p.a?.n ?? 0}/${p.b?.n ?? 0}` },
    {
      key: "p_max",
      label: "Top probability A/B",
      right: true,
      title: "Median probability of its favourite action",
      value: (p) => (p.b?.p_max_median ?? 0) - (p.a?.p_max_median ?? 0),
      render: (p) => `${pct(p.a?.p_max_median)} / ${pct(p.b?.p_max_median)}`,
    },
    ...rateCols("top", "Took favourite", top),
    ...rateCols("unlikely", `Under ${pct(a.unlikely)}`, unlikely),
  ];
  return (
    <>
      <Heads a={a.batch} b={b.batch} />
      <p className="note">
        Steps with a choice: A {a.steps.toLocaleString()}, B {b.steps.toLocaleString()}. Intervals count steps, which overstates the certainty.
      </p>
      <Filtered rows={rows} cols={cols} initial={{ key: "n", desc: true }} differsOn={(p) => top(p).real || unlikely(p).real} />
    </>
  );
}

// ------------------------------------------------------------------ page

/** Two batches side by side (`/compare?a=&b=&view=`), e.g. two agent checkpoints. */
export default function Compare() {
  const [sp, setSp] = useSearchParams();
  const batches = (useBatches().data?.batches ?? []).filter((x) => x.supported);
  const set = (k: string, v: string) => {
    const n = new URLSearchParams(sp);
    if (v) n.set(k, v);
    else n.delete(k);
    setSp(n, { replace: true });
  };
  const a = sp.get("a") ?? "";
  const b = sp.get("b") ?? "";
  const view = COMPARE_VIEWS.some((v) => v.key === sp.get("view")) ? sp.get("view")! : "overview";
  const f: StatsFilter = { character: sp.get("character") ?? "", ascension: sp.get("ascension") ?? "", players: sp.get("players") ?? "", augmented: sp.get("augmented") ?? "" };
  const q: Q = { a, b, f };
  // The filter choices: what either batch has.
  const fa = useStats<object>(a, "overview", {}).data?.facets;
  const fb = useStats<object>(b, "overview", {}).data?.facets;
  const union = <T,>(x: T[] = [], y: T[] = []) => [...new Set([...x, ...y])].sort();
  const choose = (k: "character" | "ascension" | "players", label: string, opts: (string | number)[]) => (
    <label className="dim">
      {label}{" "}
      <select value={f[k] ?? ""} onChange={(e) => set(k, e.target.value)}>
        <option value="">all</option>
        {opts.map((o) => (
          <option key={o} value={String(o)}>
            {typeof o === "string" ? humanize(o) : o}
          </option>
        ))}
      </select>
    </label>
  );
  const pickBatch = (k: "a" | "b") => (
    <label className="dim">
      {k.toUpperCase()}{" "}
      <select value={k === "a" ? a : b} onChange={(e) => set(k, e.target.value)}>
        <option value="">choose a batch</option>
        {batches.map((x) => (
          <option key={x.name} value={x.name}>
            {x.name} ({x.runs} runs, {x.manifest.policy})
          </option>
        ))}
      </select>
    </label>
  );
  return (
    <section className="runs compare">
      <div className="batch-head">
        <h1>Compare batches</h1>
        <div className="filters">
          {pickBatch("a")}
          {pickBatch("b")}
          <button onClick={() => (a || b) && setSp(new URLSearchParams({ ...Object.fromEntries(sp), a: b, b: a }), { replace: true })} title="Swap A and B">
            ⇄
          </button>
        </div>
        <nav className="tabs">
          {COMPARE_VIEWS.map((v) => (
            <Link key={v.key} to={`?${new URLSearchParams({ ...Object.fromEntries(sp), view: v.key })}`} className={view === v.key ? "on" : ""}>
              {v.label}
            </Link>
          ))}
        </nav>
      </div>
      <div className="stats-body">
        <div className="filters" style={{ marginBottom: 10 }}>
          {choose("character", "Character", union(fa?.character, fb?.character))}
          {choose("ascension", "Ascension", union(fa?.ascension, fb?.ascension))}
          {union(fa?.players, fb?.players).length > 1 && choose("players", "Players", union(fa?.players, fb?.players))}
          <label className="dim">
            Augmented runs{" "}
            <select value={f.augmented} onChange={(e) => set("augmented", e.target.value)}>
              <option value="">left out (kept for staged fights)</option>
              <option value="exclude">left out</option>
              <option value="include">included</option>
              <option value="only">only</option>
            </select>
          </label>
        </div>
        {!a || !b ? (
          <div className="empty">Choose two batches to compare.</div>
        ) : view === "overview" ? (
          <OverviewCompare q={q} />
        ) : view === "fights" ? (
          <FightsCompare q={q} />
        ) : view === "agent" ? (
          <AgentCompare q={q} />
        ) : (
          <CardsCompare q={q} kind={view as "cards" | "relics"} />
        )}
      </div>
    </section>
  );
}
