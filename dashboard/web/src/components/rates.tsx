import { differs, intervalText, rateInterval } from "../derive/interval";

/** Rates over fewer than this many samples are also shown faint. */
export const MIN_N = 10;

export const pct = (v: number | null | undefined, digits = 0) => (v == null ? "—" : `${(100 * v).toFixed(digits)}%`);
export const num = (v: number | null | undefined, digits = 1) => (v == null ? "—" : v.toFixed(digits));

/** A rate with a bar and its 95% interval as a whisker over the bar. */
export function Rate({ v, n, bar = true }: { v: number | null | undefined; n: number; bar?: boolean }) {
  if (v == null) return <span className="faint">—</span>;
  const ci = rateInterval(v, n);
  return (
    <span className={n < MIN_N ? "lown" : ""} title={`${pct(v, 1)} of ${n} · 95% interval ${intervalText(ci)}`}>
      {pct(v)}
      {bar && <RateBar v={v} ci={ci} faint={n < MIN_N} />}
    </span>
  );
}

export function RateBar({ v, ci, faint, width = 40 }: { v: number; ci: [number, number]; faint?: boolean; width?: number }) {
  return (
    <span className="ratebar-wrap" style={{ width }}>
      <span className="ratebar" style={{ width: Math.round(width * v), opacity: faint ? 0.35 : 1 }} />
      <span className="ratewhisker" style={{ left: Math.round(width * ci[0]), width: Math.max(1, Math.round(width * (ci[1] - ci[0]))) }} />
    </span>
  );
}

/** A difference in points, coloured only when it is beyond chance. */
export function Delta({ d, real }: { d: number; real: boolean }) {
  if (Math.abs(d) < 0.005) return null;
  return (
    <span className={real ? (d > 0 ? "delta-up" : "delta-down") : "faint"} title={real ? "Beyond chance (95%)" : "Within chance: could be noise"}>
      ({d > 0 ? "+" : "−"}
      {Math.abs(100 * d).toFixed(0)})
    </span>
  );
}

/** A win rate, and how far it is from the selection's (`base` over `baseN`). */
export function WinWith({ v, n, base, baseN }: { v: number | null | undefined; n: number; base: number | null; baseN: number }) {
  if (v == null || n === 0) return <span className="faint">—</span>;
  const d = base == null ? 0 : v - base;
  return (
    <span className={n < MIN_N ? "lown" : ""} title={`${n} player-runs · 95% interval ${intervalText(rateInterval(v, n))}; the selection wins ${pct(base, 1)}`}>
      {pct(v)} {base != null && <Delta d={d} real={differs(v, n, base, baseN)} />}
    </span>
  );
}
