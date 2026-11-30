import { expect, it } from "vitest";
import { joinRows, rateDiff } from "./compare";

it("joins rows by id", () => {
  const p = joinRows([{ id: "Bash", v: 1 }, { id: "Anchor", v: 2 }], [{ id: "Anchor", v: 3 }, { id: "Zap", v: 4 }, { id: null, v: 5 }]);
  expect(p.map((x) => [x.id, x.a?.v, x.b?.v])).toEqual([
    ["Bash", 1, undefined],
    ["Anchor", 2, 3],
    ["Zap", undefined, 4],
  ]);
});

it("says whether a rate moved beyond chance", () => {
  const row = (rate: number, n: number) => ({ id: "x", rate, n });
  const small = rateDiff({ id: "x", a: row(0.5, 10), b: row(0.7, 10) }, (r) => r.rate, (r) => r.n);
  expect(small.d).toBeCloseTo(0.2);
  expect(small.real).toBe(false);
  const big = rateDiff({ id: "x", a: row(0.5, 2000), b: row(0.7, 2000) }, (r) => r.rate, (r) => r.n);
  expect(big.real).toBe(true);
  const one = rateDiff({ id: "x", a: row(0.5, 10) }, (r) => r.rate, (r) => r.n);
  expect(one.d).toBeNull();
  expect(one.b).toBeNull();
});
