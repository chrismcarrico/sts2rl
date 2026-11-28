import { useEffect } from "react";
import { Link } from "react-router";
import { type StatsFilter, useOccurrences } from "../api";
import { humanize } from "../derive/names";

/** A drawer listing the runs (cards, relics) or fights (encounters) behind one table row. */
export default function Occurrences({
  batch,
  kind,
  id,
  title,
  f,
  onClose,
}: {
  batch: string;
  kind: "card" | "relic" | "encounter";
  id: string;
  title: string;
  f: StatsFilter;
  onClose: () => void;
}) {
  const q = useOccurrences(batch, kind, id, f);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);
  const base = `/b/${encodeURIComponent(batch)}/r`;
  const rows = q.data?.rows ?? [];
  const seatQ = (seat: number) => (seat ? `&seat=${seat}` : "");
  return (
    <aside className="drawer" aria-label={title}>
      <div className="drawer-head">
        <b>{title}</b>
        <span className="dim">{kind === "encounter" ? `${rows.length} fights` : `${rows.length} runs`}</span>
        <div style={{ flex: 1 }} />
        <button onClick={onClose} title="Close (Esc)">
          ✕
        </button>
      </div>
      <div className="drawer-body">
        {q.error && <div className="error">{String((q.error as Error).message)}</div>}
        {!q.data && !q.error && <div className="dim">Loading…</div>}
        {rows.length === 500 && <p className="note">Showing the first 500.</p>}
        {rows.map((o) =>
          kind === "encounter" ? (
            <Link key={`${o.run_id}-${o.seat}-${o.idx}`} className="occ" to={`${base}/${o.run_id}/fight/${o.idx}${o.seat ? `?seat=${o.seat}` : ""}`}>
              <span className="num">run {o.run_id}</span>
              <span className="dim">{humanize(o.character)}</span>
              <span className={o.result === "loss" ? "bad" : o.result === "win" ? "" : "warn"}>{o.result === "win" ? "won" : o.result === "loss" ? "died" : "unfinished"}</span>
              <span className="dim num">
                F{o.floor} · {o.rounds} rounds{o.hp_lost != null ? ` · −${o.hp_lost} HP` : ""}
              </span>
            </Link>
          ) : (
            <Link key={`${o.run_id}-${o.seat}`} className="occ" to={`${base}/${o.run_id}?f=${o.fi}${seatQ(o.seat)}`}>
              <span className="num">run {o.run_id}</span>
              <span className="dim">{humanize(o.character)}</span>
              <span>
                {o.picked ? `taken${o.first_pick_floor != null ? ` F${o.first_pick_floor}` : ""}` : o.offered ? "passed over" : o.in_final ? "had it" : "used"}
              </span>
              <span className="dim num">
                {o.triggers ? `${o.triggers}× ` : ""}
                {o.damage ? `${o.damage} dmg ` : ""}
                {o.block ? `${o.block} block ` : ""}
              </span>
              <span className={o.victory ? "good" : "dim"}>{o.victory ? "won" : `ended F${o.run_floor}`}</span>
            </Link>
          ),
        )}
      </div>
    </aside>
  );
}
