import { useQuery } from "@tanstack/react-query";
import type { Manifest, RunDoc } from "./schema.gen";

export interface BatchInfo {
  name: string;
  manifest: Manifest;
  runs: number;
  updated: number;
  supported: boolean;
}

/** One row of the runs table (`sts2dash/store.py` `_COLUMNS`). */
export interface RunRow {
  run_id: number;
  seed: string;
  ascension: number;
  characters: string[];
  policy: string;
  /** `scripted` or `agent`. */
  policy_kind: string;
  /** Augment names (test settings); `augmented` if any. */
  augments: string[];
  augmented: boolean;
  /** Some augment makes HP incomparable. */
  hp_invalid: boolean;
  outcome: string;
  floor: number;
  act: number;
  combats: number;
  combats_won: number;
  bosses_slain: number;
  elites_slain: number;
  steps: number;
  death_floor: number | null;
  death_room: string | null;
  death_encounter: string | null;
  death_event: string | null;
  /** Display name of the encounter or event the run ended in. */
  death_name?: string | null;
  hp: number;
  max_hp: number;
  gold: number;
  deck_size: number;
  relics: number;
  unported: number;
}

export interface RunsPage {
  total: number;
  count: number;
  runs: RunRow[];
  facets: { outcome: string[]; character: string[]; policy: string[]; ascension: number[] };
}

export interface RunsQuery {
  outcome?: string;
  character?: string;
  policy?: string;
  ascension?: string;
  seed?: string;
  sort?: string;
  desc?: boolean;
}

async function getJSON<T>(url: string): Promise<T> {
  const r = await fetch(url);
  if (!r.ok) {
    let detail = `${r.status} ${r.statusText}`;
    try {
      detail = (await r.json()).detail ?? detail;
    } catch {
      /* not JSON */
    }
    throw new Error(detail);
  }
  return r.json() as Promise<T>;
}

// How often lists refresh, so runs show up while a batch is being recorded.
const LIVE_MS = 3000;

export function useBatches() {
  return useQuery({
    queryKey: ["batches"],
    queryFn: () => getJSON<{ logdir: string; batches: BatchInfo[] }>("/api/batches"),
    refetchInterval: LIVE_MS,
  });
}

export function useRuns(batch: string | undefined, q: RunsQuery) {
  const params = new URLSearchParams();
  for (const [k, v] of Object.entries(q)) if (v !== undefined && v !== "" && v !== false) params.set(k, String(v));
  params.set("limit", "5000");
  return useQuery({
    queryKey: ["runs", batch, params.toString()],
    queryFn: () => getJSON<RunsPage>(`/api/batches/${encodeURIComponent(batch!)}/runs?${params}`),
    enabled: !!batch,
    refetchInterval: LIVE_MS,
    placeholderData: (prev) => prev,
  });
}

/** A run document never changes once written. */
export function useRun(batch: string, runId: number) {
  return useQuery({
    queryKey: ["run", batch, runId],
    queryFn: () => getJSON<RunDoc>(`/api/batches/${encodeURIComponent(batch)}/runs/${runId}`),
    staleTime: Infinity,
  });
}

export interface StatsFilter {
  /** Augmented runs (test settings): "" = left out (the default), "include" or "only". */
  augmented?: string;
  character?: string;
  policy?: string;
  ascension?: string;
  players?: string;
}

/** A stats view of a batch (`sts2dash/stats.py`); refreshed while the batch records. */
export function useStats<T>(batch: string, view: string, f: StatsFilter) {
  const params = new URLSearchParams();
  for (const [k, v] of Object.entries(f)) if (v) params.set(k, v);
  return useQuery({
    queryKey: ["stats", batch, view, params.toString()],
    queryFn: () => getJSON<T & StatsCommon>(`/api/batches/${encodeURIComponent(batch)}/stats/${view}?${params}`),
    enabled: !!batch,
    refetchInterval: 5000,
    // Keep showing the last result while filters change, but never another view's data.
    placeholderData: (prev, prevQuery) => (prevQuery?.queryKey[2] === view && prevQuery?.queryKey[1] === batch ? prev : undefined),
  });
}

/** One stats view of two batches under the same filters (the policy filter does not apply). */
export function useCompare<T>(a: string, b: string, view: string, f: StatsFilter) {
  const params = new URLSearchParams({ a, b });
  for (const [k, v] of Object.entries(f)) if (v && k !== "policy") params.set(k, v);
  return useQuery({
    queryKey: ["compare", view, params.toString()],
    queryFn: () => getJSON<{ a: T & StatsCommon & { batch: string }; b: T & StatsCommon & { batch: string } }>(`/api/compare/${view}?${params}`),
    enabled: !!a && !!b,
    refetchInterval: 5000,
    placeholderData: (prev, prevQuery) => (prevQuery?.queryKey[1] === view ? prev : undefined),
  });
}

export interface Baseline {
  n: number;
  win_rate: number | null;
  avg_floor: number | null;
  /** Augmented player-runs included, and how many of them have incomparable HP. */
  augmented: number;
  hp_invalid: number;
  /** Augmented player-runs the filter left out. */
  augmented_excluded: number;
}

export interface StatsCommon {
  baseline: Baseline;
  facets: { character: string[]; policy: string[]; ascension: number[]; players: number[]; augments: string[] };
  loaded: number;
}

export interface Occurrence {
  run_id: number;
  seat: number;
  character: string;
  victory: boolean;
  run_floor: number;
  fi: number;
  // cards and relics
  offered?: number;
  picked?: number;
  first_pick_floor?: number | null;
  in_final?: boolean;
  triggers?: number;
  damage?: number;
  block?: number;
  // encounters
  idx?: number;
  floor?: number;
  result?: string;
  rounds?: number;
  hp_lost?: number | null;
  damage_dealt?: number;
}

/** The runs (or fights) behind a row of the cards, relics or fights view. */
export function useOccurrences(batch: string, kind: string, id: string | null, f: StatsFilter) {
  const params = new URLSearchParams({ kind, id: id ?? "" });
  for (const [k, v] of Object.entries(f)) if (v) params.set(k, v);
  return useQuery({
    queryKey: ["occ", batch, params.toString()],
    queryFn: () => getJSON<{ rows: Occurrence[] }>(`/api/batches/${encodeURIComponent(batch)}/occurrences?${params}`),
    enabled: !!id,
  });
}
