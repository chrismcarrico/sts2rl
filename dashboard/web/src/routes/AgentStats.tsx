import { Link } from "react-router";
import { type StatsFilter, useStats } from "../api";
import { num, pct, Rate } from "../components/rates";
import SortTable, { type Column } from "../components/SortTable";
import { humanize, KIND_LABEL } from "../derive/names";
import { Loading } from "./Stats";

export interface KindRow {
  place: "decision" | "fight";
  kind: string;
  n: number;
  runs: number;
  p_max_median: number;
  entropy: number;
  n_legal: number;
  top_rate: number;
  unlikely_rate: number;
  very_unlikely_rate: number;
}

export interface ValueBin {
  act: number;
  bin: number;
  n: number;
  runs: number;
  lo: number;
  hi: number;
  value: number;
  win_rate: number;
  run_floor: number;
}

export interface Example {
  run_id: number;
  seat: number;
  fi: number;
  floor: number;
  place: string;
  kind: string;
  p_taken: number;
  p_max: number;
  n_legal: number;
  victory: boolean;
}

export interface AgentData {
  steps: number;
  valued: number;
  unlikely: number;
  by_kind: KindRow[];
  values: ValueBin[];
  examples: Example[];
}

export const kindName = (r: { place: string; kind: string }) => (r.place === "decision" ? KIND_LABEL[r.kind] ?? humanize(r.kind) : `Fight: ${humanize(r.kind)}`);

/** How sure the agent is, how often it goes against itself, and whether its values track outcomes. */
export default function AgentView({ batch, f }: { batch: string; f: StatsFilter }) {
  const q = useStats<AgentData>(batch, "agent", f);
  if (!q.data) return <Loading q={q} />;
  const d = q.data;
  if (d.steps === 0)
    return <div className="empty">No agent steps in this selection: the runs were played by a scripted policy, or recorded without the agent's probabilities.</div>;
  const u = pct(d.unlikely);
  const cols: Column<KindRow>[] = [
    { key: "kind", label: "Decision", value: kindName, render: kindName },
    { key: "n", label: "Steps", right: true, title: "Steps with two or more legal actions" },
    { key: "n_legal", label: "Options", right: true, title: "Average number of legal actions", render: (r) => num(r.n_legal) },
    { key: "p_max_median", label: "Top probability", right: true, title: "Median probability of the agent's favourite action: how sure it is", render: (r) => pct(r.p_max_median) },
    { key: "entropy", label: "Entropy", right: true, title: "Average entropy over log(options): 0 is certain, 1 is uniform", render: (r) => num(r.entropy, 2) },
    { key: "top_rate", label: "Took its favourite", right: true, render: (r) => <Rate v={r.top_rate} n={r.n} /> },
    { key: "unlikely_rate", label: `Took one under ${u}`, right: true, title: `Took an action it gave less than ${u}`, render: (r) => <Rate v={r.unlikely_rate} n={r.n} /> },
    { key: "very_unlikely_rate", label: `under ${pct(d.unlikely / 2)}`, right: true, render: (r) => <Rate v={r.very_unlikely_rate} n={r.n} /> },
  ];
  const acts = [...new Set(d.values.map((v) => v.act))].sort();
  const base = `/b/${encodeURIComponent(batch)}/r`;
  return (
    <>
      <p className="note">
        {d.steps.toLocaleString()} steps where the agent had a choice{d.valued ? `, ${d.valued.toLocaleString()} with a value estimate` : ""}. Actions are
        sampled from its distribution when recorded that way, so it sometimes takes actions it rated unlikely; a batch recorded with{" "}
        <span className="mono">--greedy</span> always takes its favourite. Intervals count steps, which overstates the certainty: steps of one run are not
        independent.
      </p>
      <h3>How sure it is, by decision</h3>
      <SortTable rows={d.by_kind} cols={cols} initial={{ key: "n", desc: true }} rowKey={(r) => `${r.place}:${r.kind}`} />
      <h3 style={{ marginTop: 24 }}>Value estimate against how the run went</h3>
      {d.valued === 0 ? (
        <p className="dim">No value estimates were recorded (a uniform agent has none).</p>
      ) : (
        <>
          <p className="note">
            Each act's value estimates in tenths, lowest first, with the win rate and floor of the runs they came from. Values that track outcomes rise with
            the win rate. Win-rate intervals count runs.
          </p>
          <div className="grid2">
            {acts.map((act) => (
              <div key={act} className="card-block">
                <h3>Act {act}</h3>
                <table className="grid">
                  <thead>
                    <tr>
                      <th>Value</th>
                      <th className="r">Steps</th>
                      <th className="r">Runs</th>
                      <th className="r">Win rate</th>
                      <th className="r">Floor</th>
                    </tr>
                  </thead>
                  <tbody>
                    {d.values
                      .filter((v) => v.act === act)
                      .map((v) => (
                        <tr key={v.bin}>
                          <td className="num" title={`mean ${v.value.toFixed(3)}`}>
                            {v.lo.toFixed(2)} – {v.hi.toFixed(2)}
                          </td>
                          <td className="r num">{v.n}</td>
                          <td className="r num">{v.runs}</td>
                          <td className="r">
                            <Rate v={v.win_rate} n={v.runs} />
                          </td>
                          <td className="r num">{num(v.run_floor)}</td>
                        </tr>
                      ))}
                  </tbody>
                </table>
              </div>
            ))}
          </div>
        </>
      )}
      <h3 style={{ marginTop: 24 }}>Least likely actions taken</h3>
      {d.examples.length === 0 ? (
        <p className="dim">It never took an action it gave less than {u}.</p>
      ) : (
        <table className="grid">
          <thead>
            <tr>
              <th>Run</th>
              <th>Floor</th>
              <th>Decision</th>
              <th className="r">Its probability</th>
              <th className="r">Its favourite's</th>
              <th className="r">Options</th>
            </tr>
          </thead>
          <tbody>
            {d.examples.map((e, i) => (
              <tr key={i}>
                <td>
                  <Link to={`${base}/${e.run_id}?f=${e.fi}${e.seat ? `&seat=${e.seat}` : ""}`}>run {e.run_id}</Link>{" "}
                  <span className={e.victory ? "good" : "faint"}>{e.victory ? "won" : "lost"}</span>
                </td>
                <td className="num">{e.floor}</td>
                <td>{kindName(e)}</td>
                <td className="r num">{pct(e.p_taken, 1)}</td>
                <td className="r num">{pct(e.p_max)}</td>
                <td className="r num">{e.n_legal}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </>
  );
}
