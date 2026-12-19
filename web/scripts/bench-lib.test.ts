import { describe, expect, test } from "vitest";
import { type BenchEntry, collect, compare, FRAME_BUDGET_MS, formatCompare, loadWarning } from "./bench-lib.ts";

const result = (p50: number, p75 = p50, min = p50, samplesCount = 20) => ({
  latency: { p50, p75, min, samplesCount, mean: p50, p99: p75 },
  throughput: {},
  period: p50,
  totalTime: p50 * samplesCount,
});
const entry = (median: number, p75 = median): BenchEntry => ({ median, p75, min: median, samples: 20 });

describe("collect", () => {
  test("keeps median, p75, min and the sample count, by name, sorted", () => {
    const got = collect([
      ["b.select.frame.json", result(0.6000004, 0.7, 0.4)],
      ["a.mount.frame.json", result(2)],
      ["a.mount.frame.cpuprofile", {}],
    ]);
    expect(Object.keys(got)).toEqual(["a.mount.frame", "b.select.frame"]);
    expect(got["b.select.frame"]).toEqual({ median: 0.6, p75: 0.7, min: 0.4, samples: 20 });
  });

  test("refuses a file that isn't a bench result", () => {
    expect(() => collect([["x.json", { foo: 1 }]])).toThrow(/x\.json/);
  });
});

describe("compare", () => {
  const base = { a: entry(10), b: entry(2), c: entry(1), d: entry(5) };

  test("flags a notable change both ways, and ignores one under the noise floor", () => {
    const rows = compare(base, { a: entry(13), b: entry(1.4), c: entry(1.4) });
    const by = Object.fromEntries(rows.map((r) => [r.name, r]));
    expect(by.a).toMatchObject({ delta: 3, flag: "slower" });
    expect(by.a.ratio).toBeCloseTo(0.3);
    expect(by.b.flag).toBe("faster");
    // +40 %, but only 0.4 ms: within the timer's resolution.
    expect(by.c.flag).toBeUndefined();
  });

  test("a change of 20 % or less is not called out", () => {
    expect(compare(base, { a: entry(12) })[0].flag).toBeUndefined();
  });

  test("a filtered run leaves out the benches it didn't run, unless asked", () => {
    expect(compare(base, { a: entry(10) }).map((r) => r.name)).toEqual(["a"]);
    const all = compare(base, { a: entry(10), z: entry(1) }, true);
    expect(all.map((r) => [r.name, r.flag])).toEqual([
      ["a", undefined],
      ["b", "gone"],
      ["c", "gone"],
      ["d", "gone"],
      ["z", "new"],
    ]);
  });

  test("over budget is the current median above one 60 Hz frame", () => {
    const rows = compare(base, { a: entry(FRAME_BUDGET_MS + 0.1), b: entry(FRAME_BUDGET_MS) });
    expect(rows.map((r) => r.overBudget)).toEqual([true, false]);
  });
});

test("formatCompare aligns the table and tallies it", () => {
  const text = formatCompare(compare({ a: entry(10), b: entry(2) }, { a: entry(20), b: entry(2), n: entry(1) }));
  const lines = text.split("\n");
  expect(lines[0]).toMatch(/^bench\s+base median\s+now median/);
  expect(lines[1]).toMatch(/^a\s+10\.00\s+20\.00\s+\+10\.00\s+\+100%\s+20\.00\s+slower, over budget$/);
  expect(lines[3]).toMatch(/^n\s+—\s+1\.00/);
  expect(lines.at(-1)).toBe("3 benches: 1 slower, 0 faster, 1 new, 0 gone; 1 over the 16.7 ms budget");
});

test("loadWarning speaks up above half the cores", () => {
  expect(loadWarning([6, 5, 4], 24)).toBeNull();
  expect(loadWarning([12, 5, 4], 24)).toBeNull();
  expect(loadWarning([12.5, 5, 4], 24)).toContain("12.5 on 24 cores");
});
