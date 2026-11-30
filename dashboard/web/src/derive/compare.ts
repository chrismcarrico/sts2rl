import { differs } from "./interval";

/** A row of each batch for the same id (either may be missing). */
export interface Pair<T> {
  id: string;
  a?: T;
  b?: T;
}

/** Joins two views' rows by `id`, in A's order and then B's rows A lacks. */
export function joinRows<T extends { id: string | null }>(a: T[], b: T[]): Pair<T>[] {
  const out = new Map<string, Pair<T>>();
  for (const r of a) if (r.id != null) out.set(r.id, { id: r.id, a: r });
  for (const r of b) {
    if (r.id == null) continue;
    const p = out.get(r.id);
    if (p) p.b = r;
    else out.set(r.id, { id: r.id, b: r });
  }
  return [...out.values()];
}

export interface RateDiff {
  a: number | null;
  b: number | null;
  na: number;
  nb: number;
  /** B − A, when both have it. */
  d: number | null;
  /** The difference is beyond chance (95%). */
  real: boolean;
}

/** How rate `rate` (over sample size `n`) moved from A to B. */
export function rateDiff<T>(p: Pair<T>, rate: (r: T) => number | null | undefined, n: (r: T) => number): RateDiff {
  const a = p.a ? rate(p.a) ?? null : null;
  const b = p.b ? rate(p.b) ?? null : null;
  const na = p.a ? n(p.a) : 0;
  const nb = p.b ? n(p.b) : 0;
  const d = a != null && b != null ? b - a : null;
  return { a, b, na, nb, d, real: d != null && differs(a!, na, b!, nb) };
}
