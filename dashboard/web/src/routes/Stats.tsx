import { useState } from "react";

/** The row whose runs are shown in the drawer, kept in the URL (`?open=<id>`) so it can be linked. */
function useOpen(): [string | null, (id: string | null) => void] {
  const [sp, setSp] = useSearchParams();
  const set = (id: string | null) => {
    const n = new URLSearchParams(sp);
    if (id) n.set("open", id);
    else n.delete("open");
    setSp(n, { replace: true });
  };
  return [sp.get("open"), set];
}
import { useSearchParams } from "react-router";
import { type Baseline, type StatsFilter, useStats } from "../api";
import { HBars, ShareBars, StackedColumns } from "../components/charts";
import SortTable, { type Column } from "../components/SortTable";
import Occurrences from "../components/Occurrences";
import { humanize, roomName } from "../derive/names";

// Rates over fewer than this many samples are shown faint.
const MIN_N = 10;

const pct = (v: number | null | undefined, digits = 0) => (v == null ? "—" : `${(100 * v).toFixed(digits)}%`);
const num = (v: number | null | undefined, digits = 1) => (v == null ? "—" : v.toFixed(digits));

function Rate({ v, n, bar = true }: { v: number | null | undefined; n: number; bar?: boolean }) {
  if (v == null) return <span className="faint">—</span>;
  return (
    <span className={n < MIN_N ? "lown" : ""} title={`${n} samples`}>
      {pct(v)}
      {bar && <span className="ratebar" style={{ width: Math.round(40 * v), opacity: n < MIN_N ? 0.35 : 1 }} />}
    </span>
  );
}

/** A win rate, and how far it is from the selection's. */
function WinWith({ v, n, base }: { v: number | null | undefined; n: number; base: number | null }) {
  if (v == null || n === 0) return <span className="faint">—</span>;
  const d = base == null ? 0 : v - base;
  return (
    <span className={n < MIN_N ? "lown" : ""} title={`${n} player-runs; the selection wins ${pct(base, 1)}`}>
      {pct(v)}{" "}
      {n >= MIN_N && Math.abs(d) >= 0.005 && <span className={d > 0 ? "delta-up" : "delta-down"}>({d > 0 ? "+" : "−"}{Math.abs(100 * d).toFixed(0)})</span>}
    </span>
  );
}

function NameCell({ name, id, sub, text }: { name: string | null; id: string; sub?: string | null; text?: string | null }) {
  return (
    <span className="tip" style={{ cursor: text ? "help" : undefined }}>
      {name ?? humanize(id)}
      {sub && <span className="faint" style={{ marginLeft: 6, fontSize: 11 }}>{sub}</span>}
      {text && (
        <span className="tipbox">
          <div className="tt">{name ?? humanize(id)}</div>
          <div style={{ whiteSpace: "pre-line" }}>{text}</div>
        </span>
      )}
    </span>
  );
}

function Search({ value, onChange }: { value: string; onChange: (v: string) => void }) {
  return <input placeholder="Search" value={value} onChange={(e) => onChange(e.target.value)} style={{ width: 180, marginBottom: 8 }} />;
}

function BaselineNote({ b, what, policies }: { b: Baseline; what: string; policies?: number }) {
  return (
    <>
      {(policies ?? 0) > 1 && (
        <p className="note warn">
          This selection mixes {policies} policies. Win rates "with" a card or relic then partly measure which policy played the run: pick one policy above
          to compare within it.
        </p>
      )}
      <p className="note">
      {b.n.toLocaleString()} player-runs · win rate {pct(b.win_rate, 1)} · average floor {num(b.avg_floor)}
      {b.augmented_excluded > 0 && <> · {b.augmented_excluded} augmented left out</>}
      {b.augmented > 0 && <> · {b.augmented} augmented included{b.hp_invalid > 0 && <> ({b.hp_invalid} left out of HP numbers)</>}</>}. {what} Win rates "with" are correlations, not effects: a run that lasts
      longer collects more of everything. Rates from fewer than {MIN_N} samples are faint. Click a row for the runs behind it.
      </p>
    </>
  );
}

// ------------------------------------------------------------------ overview

interface Group {
  key: string;
  n: number;
  wins: number;
  win_rate: number;
  avg_floor: number;
}
interface Overview {
  by_character: Group[];
  by_policy: Group[];
  floors: { floor: number; ended: number; won: number }[];
  killers: { encounter: string | null; name: string | null; room: string; act: number; deaths: number }[];
}

function OverviewView({ batch, f }: { batch: string; f: StatsFilter }) {
  const q = useStats<Overview>(batch, "overview", f);
  if (!q.data) return <Loading q={q} />;
  const d = q.data;
  const b = d.baseline;
  const groupBars = (gs: Group[]) => (
    <HBars
      rows={gs.map((g) => ({ label: humanize(g.key), value: g.win_rate, faint: g.n < MIN_N, tip: [humanize(g.key), `${g.wins} wins of ${g.n}`, `avg floor ${num(g.avg_floor)}`] }))}
      max={Math.max(0.05, ...gs.map((g) => g.win_rate))}
      format={(v) => pct(v, 1)}
    />
  );
  const maxFloor = Math.max(0, ...d.floors.map((x) => x.floor));
  const xs = Array.from({ length: maxFloor }, (_, i) => i + 1);
  const at = (fl: number) => d.floors.find((x) => x.floor === fl);
  return (
    <>
      <div className="tiles">
        <div className="tile">
          <div className="v num">{b.n.toLocaleString()}</div>
          <div className="l">player-runs</div>
        </div>
        <div className="tile">
          <div className="v num">{pct(b.win_rate, 1)}</div>
          <div className="l">won</div>
        </div>
        <div className="tile">
          <div className="v num">{num(b.avg_floor)}</div>
          <div className="l">average floor reached</div>
        </div>
      </div>
      <div className="grid2">
        <div className="card-block">
          <h3>Floor reached</h3>
          <div className="sub">Where each run ended</div>
          <StackedColumns
            xs={xs}
            xLabel="Floor"
            series={[
              { name: "Ended here", color: "var(--series-2)", values: xs.map((x) => at(x)?.ended ?? 0) },
              { name: "Won", color: "var(--series-1)", values: xs.map((x) => at(x)?.won ?? 0) },
            ]}
          />
        </div>
        <div className="card-block">
          <h3>Deadliest fights</h3>
          <div className="sub">Fights the run ended in</div>
          <table className="grid">
            <tbody>
              {d.killers.map((k) => (
                <tr key={k.encounter ?? ""} style={{ cursor: "default" }}>
                  <td>{k.name ?? (k.encounter ? humanize(k.encounter) : "—")}</td>
                  <td className="dim">
                    {roomName(k.room)} · act {k.act}
                  </td>
                  <td className="r num">{k.deaths}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <div className="card-block">
          <h3>Win rate by character</h3>
          <div className="sub">Hover for counts</div>
          {groupBars(d.by_character)}
        </div>
        <div className="card-block">
          <h3>Win rate by policy</h3>
          <div className="sub">Hover for counts</div>
          {groupBars(d.by_policy)}
        </div>
      </div>
    </>
  );
}

// ------------------------------------------------------------------ cards

interface CardRow {
  id: string;
  name: string | null;
  rarity: string | null;
  card_type: string | null;
  text: string | null;
  offered: number;
  picked: number;
  pick_rate: number | null;
  shop_offered: number;
  bought: number;
  removed: number;
  upgraded: number;
  transformed: number;
  runs_with: number;
  win_with: number | null;
  floor_with: number | null;
  runs_played: number;
  plays: number;
  damage_per_play: number | null;
  block_per_play: number | null;
  damage_per_run: number | null;
}

function CardsView({ batch, f }: { batch: string; f: StatsFilter }) {
  const q = useStats<{ rows: CardRow[] }>(batch, "cards", f);
  const [search, setSearch] = useState("");
  const [openId, setOpenId] = useOpen();
  if (!q.data) return <Loading q={q} />;
  const b = q.data.baseline;
  const rows = q.data.rows.filter((r) => !search || `${r.name ?? ""} ${r.id}`.toLowerCase().includes(search.toLowerCase()));
  // Each character's Strike is its own card, all named "Strike": tell them apart by id.
  const seen = new Map<string, number>();
  for (const r of q.data.rows) seen.set(r.name ?? r.id, (seen.get(r.name ?? r.id) ?? 0) + 1);
  const label = (r: CardRow) => ((seen.get(r.name ?? r.id) ?? 0) > 1 ? `${r.name} (${humanize(r.id)})` : r.name);
  const cols: Column<CardRow>[] = [
    { key: "name", label: "Card", value: (r) => r.name ?? r.id, render: (r) => <NameCell name={label(r)} id={r.id} sub={[r.rarity, r.card_type].filter(Boolean).join(" ")} text={r.text} /> },
    { key: "offered", label: "Offered", right: true, title: "Times offered as a card reward" },
    { key: "picked", label: "Picked", right: true },
    { key: "pick_rate", label: "Pick rate", right: true, render: (r) => <Rate v={r.pick_rate} n={r.offered} /> },
    { key: "bought", label: "Bought", right: true, title: "Bought in a shop / times on sale", render: (r) => (r.shop_offered ? `${r.bought}/${r.shop_offered}` : <span className="faint">—</span>) },
    { key: "runs_with", label: "In final decks", right: true },
    { key: "win_with", label: "Win rate with", right: true, title: "Win rate of player-runs that ended with it (and the difference from the selection's)", render: (r) => <WinWith v={r.win_with} n={r.runs_with} base={b.win_rate} /> },
    { key: "floor_with", label: "Floor with", right: true, render: (r) => <span className={r.runs_with < MIN_N ? "lown" : ""}>{num(r.floor_with)}</span> },
    { key: "plays", label: "Plays", right: true },
    { key: "damage_per_play", label: "Dmg/play", right: true, render: (r) => num(r.damage_per_play) },
    { key: "block_per_play", label: "Block/play", right: true, render: (r) => num(r.block_per_play) },
    { key: "upgraded", label: "Upgraded", right: true },
    { key: "removed", label: "Removed", right: true },
  ];
  return (
    <>
      <BaselineNote b={b} policies={f.policy ? 1 : q.data.facets.policy.length} what="Offers and picks count card rewards; plays and damage come from every fight." />
      <Search value={search} onChange={setSearch} />
      <SortTable rows={rows} cols={cols} initial={{ key: "offered", desc: true }} rowKey={(r) => r.id} onRow={(r) => setOpenId(r.id)} />
      {openId && (
        <Occurrences batch={batch} kind="card" id={openId} title={label(q.data.rows.find((r) => r.id === openId) ?? ({ id: openId, name: null } as CardRow)) ?? openId} f={f} onClose={() => setOpenId(null)} />
      )}
    </>
  );
}

// ------------------------------------------------------------------ relics

interface RelicRow {
  id: string;
  name: string | null;
  rarity: string | null;
  text: string | null;
  offered: number;
  picked: number;
  pick_rate: number | null;
  shop_offered: number;
  bought: number;
  runs_with: number;
  win_with: number | null;
  floor_with: number | null;
  triggers_per_run: number | null;
  damage_per_run: number | null;
  block_per_run: number | null;
  heal_per_run: number | null;
  modified_per_run: number | null;
}

function RelicsView({ batch, f }: { batch: string; f: StatsFilter }) {
  const q = useStats<{ rows: RelicRow[] }>(batch, "relics", f);
  const [search, setSearch] = useState("");
  const [openId, setOpenId] = useOpen();
  if (!q.data) return <Loading q={q} />;
  const b = q.data.baseline;
  const rows = q.data.rows.filter((r) => !search || (r.name ?? r.id).toLowerCase().includes(search.toLowerCase()));
  const per = (v: number | null) => (v ? num(v) : <span className="faint">—</span>);
  const cols: Column<RelicRow>[] = [
    { key: "name", label: "Relic", value: (r) => r.name ?? r.id, render: (r) => <NameCell name={r.name} id={r.id} sub={r.rarity?.replace(" Relic", "")} text={r.text} /> },
    { key: "offered", label: "Offered", right: true, title: "Offered as a reward, in a shop or by an event" },
    { key: "pick_rate", label: "Taken", right: true, render: (r) => <Rate v={r.pick_rate} n={r.offered} /> },
    { key: "bought", label: "Bought", right: true, render: (r) => (r.shop_offered ? `${r.bought}/${r.shop_offered}` : <span className="faint">—</span>) },
    { key: "runs_with", label: "Runs with", right: true },
    { key: "win_with", label: "Win rate with", right: true, render: (r) => <WinWith v={r.win_with} n={r.runs_with} base={b.win_rate} /> },
    { key: "floor_with", label: "Floor with", right: true, render: (r) => <span className={r.runs_with < MIN_N ? "lown" : ""}>{num(r.floor_with)}</span> },
    { key: "triggers_per_run", label: "Triggers/run", right: true, title: "Times it went off and did something, per run that had it", render: (r) => per(r.triggers_per_run) },
    { key: "damage_per_run", label: "Dmg/run", right: true, render: (r) => per(r.damage_per_run) },
    { key: "block_per_run", label: "Block/run", right: true, render: (r) => per(r.block_per_run) },
    { key: "heal_per_run", label: "Heal/run", right: true, render: (r) => per(r.heal_per_run) },
    { key: "modified_per_run", label: "Modified/run", right: true, title: "Damage or block amounts it changed, per run", render: (r) => per(r.modified_per_run) },
  ];
  return (
    <>
      <BaselineNote b={b} policies={f.policy ? 1 : q.data.facets.policy.length} what="What a relic did comes from the fights of the runs that had it." />
      <Search value={search} onChange={setSearch} />
      <SortTable rows={rows} cols={cols} initial={{ key: "runs_with", desc: true }} rowKey={(r) => r.id} onRow={(r) => setOpenId(r.id)} />
      {openId && (
        <Occurrences batch={batch} kind="relic" id={openId} title={q.data.rows.find((r) => r.id === openId)?.name ?? humanize(openId)} f={f} onClose={() => setOpenId(null)} />
      )}
    </>
  );
}

// ------------------------------------------------------------------ fights

interface FightRow {
  id: string | null;
  name: string | null;
  room: string;
  act: number;
  fights: number;
  losses: number;
  loss_rate: number;
  rounds: number;
  hp_lost: number | null;
  hp_lost_pct: number | null;
  hp_n: number;
  damage_dealt: number;
}

function FightsView({ batch, f }: { batch: string; f: StatsFilter }) {
  const q = useStats<{ rows: FightRow[] }>(batch, "fights", f);
  const [openId, setOpenId] = useOpen();
  if (!q.data) return <Loading q={q} />;
  const cols: Column<FightRow>[] = [
    { key: "name", label: "Encounter", value: (r) => r.name ?? r.id, render: (r) => r.name ?? (r.id ? humanize(r.id) : "—") },
    { key: "act", label: "Act", right: true },
    { key: "room", label: "Room", render: (r) => roomName(r.room) },
    { key: "fights", label: "Fights", right: true },
    { key: "losses", label: "Deaths", right: true },
    { key: "loss_rate", label: "Death rate", right: true, render: (r) => <Rate v={r.loss_rate} n={r.fights} /> },
    { key: "hp_lost", label: "HP lost", right: true, title: "Average HP lost (runs whose augments make HP incomparable are left out)", render: (r) => <span className={r.hp_n < MIN_N ? "lown" : ""}>{num(r.hp_lost)}</span> },
    { key: "hp_lost_pct", label: "% of max HP", right: true, render: (r) => <span className={r.hp_n < MIN_N ? "lown" : ""}>{pct(r.hp_lost_pct)}</span> },
    { key: "rounds", label: "Rounds", right: true, render: (r) => num(r.rounds) },
    { key: "damage_dealt", label: "Dmg dealt", right: true, render: (r) => num(r.damage_dealt, 0) },
  ];
  return (
    <>
      <BaselineNote b={q.data.baseline} what="One row per encounter, over every player in the fight." />
      <SortTable rows={q.data.rows} cols={cols} initial={{ key: "losses", desc: true }} rowKey={(r) => r.id ?? "none"} onRow={(r) => r.id && setOpenId(r.id)} />
      {openId && (
        <Occurrences batch={batch} kind="encounter" id={openId} title={q.data.rows.find((r) => r.id === openId)?.name ?? humanize(openId)} f={f} onClose={() => setOpenId(null)} />
      )}
    </>
  );
}

// ------------------------------------------------------------------ choices

interface Choices {
  path: { id: string; offered: number; picked: number; pick_rate: number; pick_rate_low_hp: number | null }[];
  rest: { bucket: number; id: string; picked: number }[];
  rest_offered: { id: string; offered: number; picked: number }[];
  card_skips: { skipped: number; rewards: number };
}

const REST_NAMES: Record<string, string> = { Heal: "Rest", Smith: "Smith" };
const BUCKETS = ["HP under 25%", "25–50%", "50–75%", "75% and up"];
const SERIES = [
  { color: "var(--series-1)" },
  { color: "var(--series-2)" },
  { color: "var(--series-3)" },
  { color: "var(--series-4)", ink: "#0b0b0b" },
];

function ChoicesView({ batch, f }: { batch: string; f: StatsFilter }) {
  const q = useStats<Choices>(batch, "choices", f);
  if (!q.data) return <Loading q={q} />;
  const d = q.data;
  // The most picked rest options get a color each; the rest fold into "Other".
  const order = d.rest_offered.map((r) => r.id);
  const named = order.slice(0, order.length > 4 ? 3 : 4);
  const series = [
    ...named.map((id, k) => ({ name: REST_NAMES[id] ?? humanize(id), ...SERIES[k] })),
    ...(order.length > named.length ? [{ name: "Other", color: "var(--series-other)" }] : []),
  ];
  const groups = BUCKETS.map((label, bi) => {
    const rows = d.rest.filter((r) => r.bucket === bi);
    const values = named.map((id) => rows.find((r) => r.id === id)?.picked ?? 0);
    if (order.length > named.length) values.push(rows.filter((r) => !named.includes(r.id)).reduce((s, r) => s + r.picked, 0));
    return { label, values };
  });
  const pathCols: Column<Choices["path"][number]>[] = [
    { key: "id", label: "Room", render: (r) => roomName(r.id) },
    { key: "offered", label: "Offered", right: true, title: "Times it was one of the next rooms on the map" },
    { key: "picked", label: "Taken", right: true },
    { key: "pick_rate", label: "Taken when offered", right: true, render: (r) => <Rate v={r.pick_rate} n={r.offered} /> },
    { key: "pick_rate_low_hp", label: "…below half HP", right: true, render: (r) => <Rate v={r.pick_rate_low_hp} n={r.offered} /> },
  ];
  const sk = d.card_skips;
  return (
    <>
      <BaselineNote b={d.baseline} what="" />
      <div className="tiles">
        <div className="tile">
          <div className="v num">{sk.rewards ? pct(sk.skipped / sk.rewards) : "—"}</div>
          <div className="l">
            card rewards skipped ({sk.skipped} of {sk.rewards})
          </div>
        </div>
      </div>
      <div className="grid2">
        <div className="card-block">
          <h3>Map: which rooms get taken</h3>
          <div className="sub">When a room type is one of the choices, how often it is the one taken</div>
          <SortTable rows={d.path} cols={pathCols} initial={{ key: "offered", desc: true }} rowKey={(r) => r.id} />
        </div>
        <div className="card-block">
          <h3>Rest sites by HP</h3>
          <div className="sub">What was done at rest sites, by HP when deciding (runs with incomparable HP left out)</div>
          <ShareBars groups={groups} series={series} minN={MIN_N} />
          <table className="grid" style={{ marginTop: 10 }}>
            <thead>
              <tr>
                <th style={{ cursor: "default" }}>Option</th>
                <th className="r" style={{ cursor: "default" }}>
                  Offered
                </th>
                <th className="r" style={{ cursor: "default" }}>
                  Picked
                </th>
              </tr>
            </thead>
            <tbody>
              {d.rest_offered.map((r) => (
                <tr key={r.id} style={{ cursor: "default" }}>
                  <td>{REST_NAMES[r.id] ?? humanize(r.id)}</td>
                  <td className="r">{r.offered}</td>
                  <td className="r">{r.picked}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </>
  );
}

// ------------------------------------------------------------------ shell

function Loading({ q }: { q: { error: unknown } }) {
  if (q.error) return <div className="error">{String((q.error as Error).message)}</div>;
  return <div className="empty">Reading the batch's runs…</div>;
}

export const VIEWS: { key: string; label: string }[] = [
  { key: "overview", label: "Overview" },
  { key: "cards", label: "Cards" },
  { key: "relics", label: "Relics" },
  { key: "fights", label: "Fights" },
  { key: "choices", label: "Choices" },
];

/** The cross-run views of a batch, with the filters they share. */
export default function Stats({ batch, view }: { batch: string; view: string }) {
  const [sp, setSp] = useSearchParams();
  const f: StatsFilter = {
    character: sp.get("character") ?? "",
    policy: sp.get("policy") ?? "",
    ascension: sp.get("ascension") ?? "",
    players: sp.get("players") ?? "",
    augmented: sp.get("augmented") ?? "",
  };
  const overview = useStats<object>(batch, "overview", {}).data;
  const facets = overview?.facets;
  const autoMode = (overview as { augmented_mode?: string } | undefined)?.augmented_mode;
  const set = (k: string, v: string) => {
    const n = new URLSearchParams(sp);
    if (v) n.set(k, v);
    else n.delete(k);
    setSp(n, { replace: true });
  };
  const sel = (k: keyof StatsFilter, label: string, opts: (string | number)[] | undefined) => (
    <label className="dim">
      {label}{" "}
      <select value={f[k] ?? ""} onChange={(e) => set(k, e.target.value)}>
        <option value="">all</option>
        {(opts ?? []).map((o) => (
          <option key={o} value={String(o)}>
            {typeof o === "string" ? humanize(o) : o}
          </option>
        ))}
      </select>
    </label>
  );
  return (
    <div className="stats-body">
      <div className="filters" style={{ marginBottom: 10 }}>
        {sel("character", "Character", facets?.character)}
        {sel("policy", "Policy", facets?.policy)}
        {sel("ascension", "Ascension", facets?.ascension)}
        {(facets?.players?.length ?? 0) > 1 && sel("players", "Players", facets?.players)}
        <label className="dim" title={`Runs with augments: test settings, not ways of playing${facets?.augments?.length ? ` (${facets.augments.join(", ")})` : ""}`}>
          Augmented runs{" "}
          <select value={f.augmented ?? ""} onChange={(e) => set("augmented", e.target.value)}>
            <option value="">{autoMode === "include" ? "included (nothing else here)" : "left out"}</option>
            <option value="exclude">left out</option>
            <option value="include">included</option>
            <option value="only">only</option>
          </select>
        </label>
      </div>
      {view === "overview" && <OverviewView batch={batch} f={f} />}
      {view === "cards" && <CardsView batch={batch} f={f} />}
      {view === "relics" && <RelicsView batch={batch} f={f} />}
      {view === "fights" && <FightsView batch={batch} f={f} />}
      {view === "choices" && <ChoicesView batch={batch} f={f} />}
    </div>
  );
}
