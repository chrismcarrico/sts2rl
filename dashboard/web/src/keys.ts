/**
 * Keyboard shortcuts. Every page or panel registers its keys with a description through
 * `useKeys`; one window listener dispatches them, and the `?` overlay lists what is registered,
 * so the help cannot drift from what the keys do.
 *
 * Groups registered later (a drawer opened over a page) are asked first. Keys are written as
 * `ArrowRight`, `Shift+ArrowLeft`, `Mod+k` (Ctrl, or ⌘ on a Mac), `d`, `[`, `?`, `Escape`.
 */

import { useEffect, useRef, useSyncExternalStore } from "react";

export interface Binding {
  /** Any of these keys runs it. */
  keys: string[];
  /** What it does, for the help. */
  label: string;
  /** Return false to let the key go on to the next group (it did nothing here). */
  run: (e: KeyboardEvent) => void | boolean;
  /** Also when typing in a text field (Escape, Mod+k). */
  inInputs?: boolean;
  /** Left out of the help. */
  hidden?: boolean;
}

export interface Group {
  id: number;
  title: string;
  bindings: Binding[];
}

let groups: Group[] = [];
let nextId = 0;
const listeners = new Set<() => void>();
const notify = () => listeners.forEach((l) => l());

const isMac = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform);

/** Whether `e` is the key written `spec`. */
export function matches(e: Pick<KeyboardEvent, "key" | "shiftKey" | "ctrlKey" | "metaKey" | "altKey">, spec: string, mac = isMac): boolean {
  const parts = spec.split("+");
  // `+` itself is never a key here, so the last part is the key.
  const key = parts.pop()!;
  const mods = new Set(parts.map((p) => p.toLowerCase()));
  const mod = mac ? e.metaKey : e.ctrlKey;
  if (mods.has("mod") !== mod) return false;
  if (!mods.has("mod") && (e.ctrlKey || e.metaKey)) return false;
  if (mods.has("alt") !== e.altKey) return false;
  // A printable key already says whether Shift was held (`?`, `D`): only check Shift for named keys.
  const named = key.length > 1;
  if (named && mods.has("shift") !== e.shiftKey) return false;
  if (key.length === 1) return e.key.toLowerCase() === key.toLowerCase() || e.key === key;
  return e.key === key;
}

/** How a key is shown in the help. */
export function keyLabel(spec: string, mac = isMac): string {
  const names: Record<string, string> = { ArrowRight: "→", ArrowLeft: "←", ArrowUp: "↑", ArrowDown: "↓", Escape: "Esc", Enter: "Enter", Mod: mac ? "⌘" : "Ctrl", Shift: "Shift", Alt: "Alt" };
  return spec
    .split("+")
    .map((p) => names[p] ?? (p.length === 1 ? p.toUpperCase() : p))
    .join(mac ? "" : "+");
}

export function register(title: string, bindings: Binding[]): number {
  const id = ++nextId;
  groups = [...groups, { id, title, bindings }];
  notify();
  return id;
}

export function update(id: number, bindings: Binding[]) {
  const sig = (bs: Binding[]) => bs.map((b) => `${b.keys.join(",")}:${b.label}:${b.hidden ?? ""}`).join("|");
  const old = groups.find((g) => g.id === id);
  groups = groups.map((g) => (g.id === id ? { ...g, bindings } : g));
  // Only the help shows bindings: tell it when what it lists changed, not on every render.
  if (old && sig(old.bindings) !== sig(bindings)) notify();
}

export function unregister(id: number) {
  groups = groups.filter((g) => g.id !== id);
  notify();
}

/** Runs the binding for `e`, newest group first; returns whether one handled it. */
export function dispatch(e: KeyboardEvent): boolean {
  const t = e.target as Element | null;
  const typing = !!t && (t instanceof HTMLInputElement || t instanceof HTMLTextAreaElement || t instanceof HTMLSelectElement || (t as HTMLElement).isContentEditable);
  for (let i = groups.length - 1; i >= 0; i--) {
    for (const b of groups[i].bindings) {
      if (typing && !b.inInputs) continue;
      if (!b.keys.some((k) => matches(e, k))) continue;
      if (b.run(e) === false) continue;
      e.preventDefault();
      return true;
    }
  }
  return false;
}

/** Installs the one window listener; returns a function that removes it. */
export function installKeys(): () => void {
  const on = (e: KeyboardEvent) => {
    dispatch(e);
  };
  window.addEventListener("keydown", on);
  return () => window.removeEventListener("keydown", on);
}

/** Registers `bindings` under `title` while the component is mounted (and `active`). */
export function useKeys(title: string, bindings: Binding[], active = true) {
  const id = useRef<number | null>(null);
  useEffect(() => {
    if (!active) return;
    const mine = register(title, []);
    id.current = mine;
    return () => {
      unregister(mine);
      id.current = null;
    };
  }, [title, active]);
  // After every render, so the bindings never hold stale state.
  useEffect(() => {
    if (id.current !== null) update(id.current, bindings);
  });
}

/** The registered groups, for the help overlay. */
export function useGroups(): Group[] {
  return useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    () => groups,
  );
}
