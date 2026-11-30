import type { Decision, OptionInfo, RunDoc } from "../schema.gen";

/**
 * What a policy (an agent) thought of each decision: the probability it gave each option and its
 * value estimate, looked up by the option and decision objects of a run document.
 */
const probs = new WeakMap<OptionInfo, number>();
const values = new WeakMap<Decision, number>();
const indexed = new WeakSet<RunDoc>();

/** The option a legal action code stands for, if any. */
function optionFor(d: Decision, code: string): OptionInfo | undefined {
  const [head, arg = ""] = code.split(":");
  if (head === "select") return d.options[Number(arg)];
  if (head === "travel") {
    const [c, r] = arg.split(",").map(Number);
    return d.options.find((o) => o.at && o.at[0] === c && o.at[1] === r);
  }
  return undefined;
}

/** Records the policy's view of every decision of `doc` (once per document). */
export function indexPolicy(doc: RunDoc): void {
  if (indexed.has(doc)) return;
  indexed.add(doc);
  for (const f of doc.floors) {
    for (const it of f.items) {
      if (it.type !== "decision") continue;
      // The first step the policy chose is its view of the screen (a multi-pick adds more).
      const step = it.steps.find((s) => s.policy?.probs);
      if (!step) continue;
      step.legal.forEach((code, i) => {
        const o = optionFor(it, code);
        const p = step.policy!.probs![i];
        if (o && p !== undefined) probs.set(o, p);
      });
      if (step.policy?.value != null) values.set(it, step.policy.value);
    }
  }
}

export function probOf(o: OptionInfo): number | undefined {
  return probs.get(o);
}

export function valueOf(d: Decision): number | undefined {
  return values.get(d);
}

/** Whether any step of the run carries a policy's view (an agent's run). */
export function hasPolicy(doc: RunDoc): boolean {
  for (const f of doc.floors)
    for (const it of f.items) {
      if (it.type === "decision" && it.steps.some((s) => s.policy)) return true;
      if (it.type === "combat" && it.actions.some((a) => a.policy)) return true;
    }
  return false;
}

/** Below this, a pick the policy made is called out as unlikely. */
export const UNLIKELY = 0.1;

export function pct(p: number): string {
  return p >= 0.995 ? "100%" : p < 0.005 ? "<1%" : `${Math.round(100 * p)}%`;
}
