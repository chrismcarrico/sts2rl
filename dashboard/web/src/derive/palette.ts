/** What Ctrl-K can jump to, and how a query picks among it. */

export interface PaletteItem {
  label: string;
  /** Shown after the label, and searched too. */
  hint: string;
  to: string;
}

export interface PaletteRun {
  run_id: number;
  seed: string;
  characters: string[];
  outcome: string;
  floor: number;
}

const STATS = [
  ["overview", "Overview"],
  ["cards", "Cards"],
  ["relics", "Relics"],
  ["fights", "Fights"],
  ["choices", "Choices"],
  ["agent", "Agent"],
] as const;

/** Every place: the batches, the current batch's stats views and runs. */
export function paletteItems(batches: string[], batch: string | undefined, runs: PaletteRun[], statsViews: readonly string[] = STATS.map((s) => s[0])): PaletteItem[] {
  const out: PaletteItem[] = batches.map((b) => ({ label: b, hint: "batch", to: `/b/${encodeURIComponent(b)}` }));
  out.push({ label: "Compare batches", hint: batch ?? "", to: batch ? `/compare?a=${encodeURIComponent(batch)}` : "/compare" });
  if (batch) {
    const b = encodeURIComponent(batch);
    for (const [key, label] of STATS) if (statsViews.includes(key)) out.push({ label: `${label} stats`, hint: batch, to: `/b/${b}/stats/${key}` });
    for (const r of runs)
      out.push({ label: `run ${r.run_id}`, hint: `${r.seed} · ${r.characters.join(", ")} · ${r.outcome} floor ${r.floor}`, to: `/b/${b}/r/${r.run_id}` });
  }
  return out;
}

/** The items matching every word of `query` (in the label or the hint), best first, at most `limit`. */
export function search(items: PaletteItem[], query: string, limit = 30): PaletteItem[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return items.slice(0, limit);
  const scored: [number, number, PaletteItem][] = [];
  items.forEach((it, i) => {
    const label = it.label.toLowerCase();
    const all = `${label} ${it.hint.toLowerCase()}`;
    if (!words.every((w) => all.includes(w))) return;
    // A label that is the query, then one that starts with it, then words in the label.
    const q = words.join(" ");
    const score = label === q || label === `run ${q}` ? 0 : label.startsWith(q) || label.startsWith(`run ${q}`) ? 1 : words.every((w) => label.includes(w)) ? 2 : 3;
    scored.push([score, i, it]);
  });
  scored.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  return scored.slice(0, limit).map((x) => x[2]);
}
