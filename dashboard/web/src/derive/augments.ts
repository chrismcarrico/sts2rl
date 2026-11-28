import type { Augment, RunDoc } from "../schema.gen";

/** `tanky (hp 2,000,000)`. */
export function augmentLabel(a: Augment): string {
  const p = a.params && typeof a.params === "object" && !Array.isArray(a.params) ? Object.entries(a.params) : [];
  const args = p.map(([k, v]) => `${k} ${typeof v === "number" ? v.toLocaleString() : String(v)}`).join(", ");
  return args ? `${a.name} (${args})` : a.name;
}

/** Whether the run's augments make its HP incomparable with ordinary runs. */
export function hpInvalid(doc: RunDoc): boolean {
  return (doc.augments ?? []).some((a) => a.affects?.includes("hp"));
}
