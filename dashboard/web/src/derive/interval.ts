/** Uncertainty of rates measured on few samples. */

/** The 95% Wilson score interval of `k` successes in `n` trials ([0, 1] when `n` is 0). */
export function wilson(k: number, n: number, z = 1.96): [number, number] {
  if (n <= 0) return [0, 1];
  const p = k / n;
  const z2 = z * z;
  const mid = (p + z2 / (2 * n)) / (1 + z2 / n);
  const half = (z / (1 + z2 / n)) * Math.sqrt((p * (1 - p)) / n + z2 / (4 * n * n));
  return [Math.max(0, mid - half), Math.min(1, mid + half)];
}

/** The interval of a rate `p` over `n` samples (the count is rounded from the rate). */
export function rateInterval(p: number, n: number): [number, number] {
  return wilson(Math.round(p * n), n);
}

/**
 * Whether two rates (`p1` over `n1`, `p2` over `n2`) differ beyond chance: a two-proportion z-test
 * at 95% (|z| > 1.96). A rate against a baseline of the same samples overstates this a little.
 */
export function differs(p1: number, n1: number, p2: number, n2: number, z = 1.96): boolean {
  if (n1 <= 0 || n2 <= 0) return false;
  const pool = (p1 * n1 + p2 * n2) / (n1 + n2);
  const se = Math.sqrt(pool * (1 - pool) * (1 / n1 + 1 / n2));
  if (se === 0) return p1 !== p2;
  return Math.abs(p1 - p2) / se > z;
}

/** `[lo, hi]` as `12–34%`. */
export function intervalText([lo, hi]: [number, number]): string {
  return `${Math.round(100 * lo)}–${Math.round(100 * hi)}%`;
}
