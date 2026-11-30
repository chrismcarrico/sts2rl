/**
 * Behaviour for every hover tip in the app: an element with class `tip` that holds a `.tipbox`
 * child (see `TipBox` in `components/bits.tsx`). CSS shows the box on hover; this adds the rest,
 * once, for the whole document:
 *
 * - Click a tip to pin its box open (click again, click elsewhere or press Escape to close). A tip
 *   inside a link, a button or an element marked `data-action` keeps its own click and is not pinned.
 * - Tips are reachable with Tab and show their box while focused (`aria-describedby`).
 * - A box that would leave the viewport opens to the left or above instead.
 * - On touch or narrow screens a pinned box is a sheet along the bottom of the screen (CSS).
 */

const TIP = ".tip";
let nextId = 0;

function boxOf(tip: Element): HTMLElement | null {
  for (const c of Array.from(tip.children)) if (c.classList.contains("tipbox")) return c as HTMLElement;
  return null;
}

/** Makes a tip focusable and links its box for screen readers. */
function prepare(tip: HTMLElement) {
  const box = boxOf(tip);
  if (!box || tip.dataset.tipReady) return;
  tip.dataset.tipReady = "1";
  if (!tip.hasAttribute("tabindex") && !tip.matches("a, button, input, select")) tip.tabIndex = 0;
  if (!box.id) box.id = `tip-${++nextId}`;
  box.setAttribute("role", "tooltip");
  tip.setAttribute("aria-describedby", box.id);
}

/** Opens the box to the left or above when it would leave the viewport. */
export function place(tip: Element) {
  const box = boxOf(tip);
  if (!box) return;
  box.classList.remove("flip-x", "flip-y");
  const r = box.getBoundingClientRect();
  if (r.width === 0) return;
  if (r.right > window.innerWidth - 8) box.classList.add("flip-x");
  if (r.bottom > window.innerHeight - 8) box.classList.add("flip-y");
}

function unpinAll(except?: Element) {
  document.querySelectorAll(".tip.pinned").forEach((t) => t !== except && t.classList.remove("pinned"));
}

/** Installs the behaviour; returns a function that removes it. */
export function installTips(root: Document = document): () => void {
  const prepareAll = (el: ParentNode) => el.querySelectorAll<HTMLElement>(TIP).forEach(prepare);
  prepareAll(root);
  const observer = new MutationObserver((records) => {
    for (const r of records)
      r.addedNodes.forEach((n) => {
        if (!(n instanceof HTMLElement)) return;
        if (n.matches(TIP)) prepare(n);
        prepareAll(n);
      });
  });
  observer.observe(root.body, { childList: true, subtree: true });

  const onOver = (e: Event) => {
    const tip = (e.target as Element).closest?.(TIP);
    if (tip) requestAnimationFrame(() => place(tip));
  };
  const onClick = (e: MouseEvent) => {
    const target = e.target as Element;
    // Clicks inside an open box (links in it, selecting text) leave it open.
    if (target.closest(".tipbox")) return;
    const tip = target.closest(TIP);
    if (!tip || !boxOf(tip) || target.closest("a, button, [data-action]")) {
      unpinAll();
      return;
    }
    const pinned = tip.classList.toggle("pinned");
    unpinAll(tip);
    if (pinned) requestAnimationFrame(() => place(tip));
  };
  const onKey = (e: KeyboardEvent) => {
    if (e.key === "Escape" && document.querySelector(".tip.pinned")) {
      unpinAll();
      // Escape closed a tip: pages should not also act on it.
      e.stopImmediatePropagation();
    } else if ((e.key === "Enter" || e.key === " ") && document.activeElement?.matches(TIP) && boxOf(document.activeElement)) {
      const tip = document.activeElement;
      tip.classList.toggle("pinned");
      unpinAll(tip);
      e.preventDefault();
    }
  };
  root.addEventListener("mouseover", onOver);
  root.addEventListener("focusin", onOver);
  root.addEventListener("click", onClick);
  // Capture, so an open tip takes Escape before a page's own handler.
  window.addEventListener("keydown", onKey, true);
  return () => {
    observer.disconnect();
    root.removeEventListener("mouseover", onOver);
    root.removeEventListener("focusin", onOver);
    root.removeEventListener("click", onClick);
    window.removeEventListener("keydown", onKey, true);
  };
}
