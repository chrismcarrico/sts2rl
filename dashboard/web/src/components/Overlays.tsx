import { useEffect, useMemo, useRef, useState } from "react";
import { useNavigate, useParams } from "react-router";
import { useBatches, useRuns } from "../api";
import { paletteItems, search } from "../derive/palette";
import { keyLabel, useGroups, useKeys } from "../keys";
import { VIEWS } from "../routes/Stats";

/** `?`: the keys of everything on screen, as registered with `useKeys`. */
function Help({ onClose }: { onClose: () => void }) {
  const groups = useGroups();
  useKeys("Help", [{ keys: ["Escape", "?"], label: "Close this help", run: onClose }]);
  const shown = groups.filter((g) => g.title !== "Help").map((g) => ({ ...g, bindings: g.bindings.filter((b) => !b.hidden) })).filter((g) => g.bindings.length);
  return (
    <div className="overlay" onClick={onClose}>
      <div className="overlay-box" role="dialog" aria-label="Keyboard shortcuts" onClick={(e) => e.stopPropagation()}>
        <h2>Keyboard</h2>
        {[...shown].reverse().map((g) => (
          <div key={g.id} className="keys-group">
            <div className="label">{g.title}</div>
            {g.bindings.map((b, i) => (
              <div key={i} className="keys-row">
                <span>
                  {b.keys.map((k) => (
                    <kbd key={k}>{keyLabel(k)}</kbd>
                  ))}
                </span>
                <span>{b.label}</span>
              </div>
            ))}
          </div>
        ))}
        <p className="faint">Tab reaches the tips on cards, relics and powers; Enter pins one open.</p>
      </div>
    </div>
  );
}

/** Ctrl-K: jump to a batch, a stats view, or a run of the current batch (by number, seed, character). */
function Palette({ onClose }: { onClose: () => void }) {
  const { batch } = useParams();
  const navigate = useNavigate();
  const batches = useBatches().data?.batches ?? [];
  const runs = useRuns(batch, {}).data?.runs ?? [];
  const [q, setQ] = useState("");
  const [sel, setSel] = useState(0);
  const items = useMemo(
    () =>
      paletteItems(
        batches.map((b) => b.name),
        batch,
        runs,
        VIEWS.map((v) => v.key),
      ),
    [batches, batch, runs],
  );
  const found = useMemo(() => search(items, q), [items, q]);
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => input.current?.focus(), []);
  useEffect(() => setSel(0), [q]);
  const go = (i: number) => {
    const it = found[i];
    if (!it) return;
    onClose();
    navigate(it.to);
  };
  useKeys("Jump to", [
    { keys: ["Escape"], label: "Close", run: onClose, inInputs: true },
    { keys: ["ArrowDown"], label: "Next match", run: () => setSel((s) => Math.min(found.length - 1, s + 1)), inInputs: true },
    { keys: ["ArrowUp"], label: "Previous match", run: () => setSel((s) => Math.max(0, s - 1)), inInputs: true },
    { keys: ["Enter"], label: "Go", run: () => go(sel), inInputs: true },
  ]);
  return (
    <div className="overlay" onClick={onClose}>
      <div className="overlay-box palette" role="dialog" aria-label="Jump to" onClick={(e) => e.stopPropagation()}>
        <input
          ref={input}
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder={batch ? `Batch, stats view, or a run of ${batch} (number, seed, character)` : "Batch"}
          aria-label="Search"
          aria-controls="palette-list"
          aria-activedescendant={found[sel] ? `palette-${sel}` : undefined}
        />
        <div id="palette-list" role="listbox" className="palette-list">
          {found.map((it, i) => (
            <div
              key={it.to}
              id={`palette-${i}`}
              role="option"
              aria-selected={i === sel}
              className={`palette-item${i === sel ? " sel" : ""}`}
              onMouseEnter={() => setSel(i)}
              onClick={() => go(i)}
            >
              <span>{it.label}</span>
              <span className="faint">{it.hint}</span>
            </div>
          ))}
          {found.length === 0 && <div className="dim">Nothing matches.</div>}
        </div>
      </div>
    </div>
  );
}

/** The app-wide keys (`?`, Ctrl-K) and the overlays they open. */
export default function Overlays() {
  const [open, setOpen] = useState<"help" | "palette" | null>(null);
  useKeys("Anywhere", [
    { keys: ["?"], label: "Show the keyboard shortcuts", run: () => setOpen("help") },
    { keys: ["Mod+k"], label: "Jump to a batch, a stats view or a run", run: () => setOpen("palette"), inInputs: true },
  ]);
  if (open === "help") return <Help onClose={() => setOpen(null)} />;
  if (open === "palette") return <Palette onClose={() => setOpen(null)} />;
  return null;
}
