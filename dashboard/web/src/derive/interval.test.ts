import { expect, it } from "vitest";
import { differs, intervalText, wilson } from "./interval";

it("gives the Wilson interval", () => {
  const [lo, hi] = wilson(5, 10);
  expect(lo).toBeCloseTo(0.2366, 3);
  expect(hi).toBeCloseTo(0.7634, 3);
  // Never outside [0, 1], even at the edges.
  expect(wilson(0, 4)[0]).toBe(0);
  expect(wilson(4, 4)[1]).toBe(1);
  expect(wilson(0, 0)).toEqual([0, 1]);
  // Narrows with more samples.
  const w = (n: number) => wilson(n / 2, n)[1] - wilson(n / 2, n)[0];
  expect(w(1000)).toBeLessThan(w(100));
  expect(intervalText(wilson(5, 10))).toBe("24–76%");
});

it("tells real differences from noise", () => {
  expect(differs(0.6, 10, 0.4, 10)).toBe(false);
  expect(differs(0.6, 1000, 0.4, 1000)).toBe(true);
  expect(differs(0.5, 0, 0.1, 100)).toBe(false);
});
