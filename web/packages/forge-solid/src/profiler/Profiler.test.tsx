// The Profiler group in jsdom: the formatting helpers, FrameGraph's statistics (quickselect against
// a sort) and ZoneTimeline's merged-run walk (against upstream's every-zone loop, counting the zones
// each visits). Drawing and pointer behaviour need a canvas and layout: Profiler.browser.test.tsx.

import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { FrameGraph, frameStats } from "./FrameGraph.tsx";
import { fmtMs, frameTone, niceStep, zoneSlot } from "./profKit.ts";
import { depthRuns, type ProfZone } from "./ZoneTimeline.tsx";

describe("profKit", () => {
  test("fmtMs picks ns, µs, ms or s with upstream's precision", () => {
    expect(fmtMs(0.0004)).toBe("400 ns");
    expect(fmtMs(0.005)).toBe("5.00 µs");
    expect(fmtMs(0.05)).toBe("50.0 µs");
    expect(fmtMs(0.5)).toBe("500 µs");
    expect(fmtMs(4.256)).toBe("4.26 ms");
    expect(fmtMs(16.67)).toBe("16.7 ms");
    expect(fmtMs(2500)).toBe("2.50 s");
  });

  test("niceStep rounds up to 1, 2 or 5 × 10ⁿ; zoneSlot is a stable 0–7 hash; frameTone by budget", () => {
    expect([0.7, 1.5, 3, 7, 0.013].map(niceStep)).toEqual([1, 2, 5, 10, 0.02]);
    expect(zoneSlot("Physics::step")).toBe(zoneSlot("Physics::step"));
    for (const n of ["a", "b", "World::update", ""]) expect(zoneSlot(n)).toBeGreaterThanOrEqual(0), expect(zoneSlot(n)).toBeLessThan(8);
    expect(frameTone(10, 16)).toBe("var(--prof-frame-ok)");
    expect(frameTone(30, 16)).toBe("var(--prof-frame-warn)");
    expect(frameTone(40, 16)).toBe("var(--prof-frame-bad)");
  });
});

describe("frameStats", () => {
  test("matches a sort-based reference on random windows, duplicates included", () => {
    let s = 99;
    const rnd = () => ((s = (s * 16807) % 2147483647) / 2147483647);
    const frames = Array.from({ length: 5000 }, () => (rnd() < 0.3 ? 16 : Math.round(rnd() * 400) / 10));
    for (let trial = 0; trial < 200; trial++) {
      const a = Math.floor(rnd() * 4999);
      const b = a + 1 + Math.floor(rnd() * (5000 - a - 1));
      const w = frames.slice(a, b);
      const sorted = [...w].sort((x, y) => x - y);
      const st = frameStats(frames, a, b, 16.67);
      expect(st).not.toBeNull();
      expect(st?.p99).toBe(sorted[Math.min(w.length - 1, Math.floor(w.length * 0.99))]);
      expect(st?.worst).toBe(sorted[w.length - 1]);
      expect(st?.over).toBe(w.filter((v) => v > 16.67).length);
      expect(st?.avg).toBeCloseTo(w.reduce((x, y) => x + y, 0) / w.length, 9);
    }
    expect(frameStats(frames, 3, 3, 16)).toBeNull();
    expect(frameStats([7], 0, 1, 16)).toEqual({ a: 0, b: 1, avg: 7, p99: 7, worst: 7, over: 0 });
  });

  test("does not reorder the frames it is given", () => {
    const f = [5, 3, 9, 1, 7];
    frameStats(f, 0, 5, 4);
    expect(f).toEqual([5, 3, 9, 1, 7]);
  });
});

describe("FrameGraph", () => {
  test("the summary covers a selected range of two or more frames", () => {
    const frames = [10, 12, 40, 14, 20, 11];
    const r = render(() => <FrameGraph frames={frames} budget={16} firstId={100} range={[1, 5]} />);
    const text = r.container.textContent ?? "";
    expect(text).toContain("Selection 101–104");
    expect(text).toContain("worst 40.0 ms");
    expect(text).toContain("2 over budget");
  });

  test("Back to live is disabled while showing the newest frames", () => {
    const r = render(() => <FrameGraph frames={[10, 11]} />);
    const b = r.getByText("Live").closest("button") as HTMLButtonElement;
    expect(b.disabled).toBe(true);
    expect(b.type).toBe("button");
  });

  test("appending a frame restyles the existing bar slots instead of making new ones", () => {
    const [f, setF] = createSignal([10, 20, 30]);
    const r = render(() => <FrameGraph frames={f()} />);
    const bars = [...r.container.querySelectorAll("[data-fg-bar]")];
    setF([...f(), 40]);
    const after = [...r.container.querySelectorAll("[data-fg-bar]")];
    expect(after.length).toBe(bars.length);
    after.forEach((el, i) => expect(el).toBe(bars[i]));
  });

  test("hover reports the frame under the pointer; uncontrolled hover shows a tooltip", () => {
    const onHover = vi.fn();
    const r = render(() => <FrameGraph frames={[10, 20, 30]} onHover={onHover} />);
    const surface = r.container.querySelector("[style*='col-resize']") as HTMLElement;
    fireEvent.mouseMove(surface, { clientX: 0 });
    expect(onHover).toHaveBeenCalledWith(2);
    expect(r.container.querySelector("[data-fg-tip]")?.textContent).toContain("Frame 2");
    fireEvent.mouseLeave(surface);
    expect(onHover).toHaveBeenLastCalledWith(null);
  });
});

/** Upstream's loop: every zone from the first in view to the last, merging sub-2px zones into runs. */
function naiveRuns(arr: ProfZone[], start: number, end: number, k: number) {
  const out: (string | number)[][] = [];
  const X = (t: number) => (t - start) * k;
  let lo = 0;
  let hi = arr.length;
  while (lo < hi) {
    const m = (lo + hi) >> 1;
    if (arr[m].end < start) lo = m + 1;
    else hi = m;
  }
  let runA = 0;
  let runB = 0;
  let inRun = false;
  let visited = 0;
  for (let j = lo; j < arr.length && arr[j].start <= end; j++) {
    visited++;
    const z = arr[j];
    const x0 = X(z.start);
    const x1 = X(z.end);
    if (x1 - x0 < 2) {
      if (inRun && x0 - runB < 2) runB = Math.max(runB, x1, runA + 1);
      else {
        if (inRun) out.push(["run", runA, runB]);
        inRun = true;
        runA = x0;
        runB = Math.max(x1, x0 + 1);
      }
      continue;
    }
    if (inRun) {
      out.push(["run", runA, runB]);
      inRun = false;
    }
    out.push(["zone", z.name, x0, x1]);
  }
  if (inRun) out.push(["run", runA, runB]);
  return { out, visited };
}

function fastRuns(arr: ProfZone[], start: number, end: number, k: number) {
  const out: (string | number)[][] = [];
  const visited = depthRuns(arr, start, end, k, {
    run: (a, b) => out.push(["run", a, b]),
    zone: (z, x0, x1) => out.push(["zone", z.name, x0, x1]),
  });
  return { out, visited };
}

/** One depth of `n` zones: bursts of tiny ones between occasional long ones, with gaps. */
function depth(n: number, seed: number): ProfZone[] {
  let s = seed;
  const rnd = () => ((s = (s * 16807) % 2147483647) / 2147483647);
  const out: ProfZone[] = [];
  let t = 0;
  for (let i = 0; i < n; i++) {
    t += rnd() < 0.1 ? rnd() * 5 : rnd() * 0.01;
    const d = rnd() < 0.02 ? 1 + rnd() * 8 : rnd() * 0.02;
    out.push({ name: `z${i}`, start: t, end: t + d, depth: 0 });
    t += d;
  }
  return out;
}

describe("depthRuns", () => {
  test("draws exactly what upstream's loop draws, at every zoom and offset", () => {
    for (let seed = 1; seed <= 12; seed++) {
      const arr = depth(4000, seed * 7919);
      const T = arr[arr.length - 1].end;
      for (const span of [T, T / 3, T / 40, T / 800]) {
        for (const off of [0, 0.37, 0.8]) {
          const start = off * (T - span);
          const end = start + span;
          for (const width of [300, 1400]) {
            const k = width / span;
            const a = naiveRuns(arr, start, end, k);
            const b = fastRuns(arr, start, end, k);
            expect(b.out, `seed ${seed} span ${span} off ${off} w ${width}`).toEqual(a.out);
            expect(b.visited).toBeLessThanOrEqual(a.visited);
          }
        }
      }
    }
  });

  test("a zoomed-out depth visits a few zones per pixel, not every zone", () => {
    // 200 000 tiny zones back to back with no gaps, 1000 px wide.
    const arr: ProfZone[] = [];
    for (let i = 0; i < 200_000; i++) arr.push({ name: "t", start: i * 0.01, end: i * 0.01 + 0.009, depth: 0 });
    const T = arr[arr.length - 1].end;
    const a = naiveRuns(arr, 0, T, 1000 / T);
    const b = fastRuns(arr, 0, T, 1000 / T);
    expect(b.out).toEqual(a.out);
    expect(a.visited).toBe(200_000);
    expect(b.visited).toBeLessThanOrEqual(2 * 1000);
  });

  test("an empty depth or a view past its end visits nothing", () => {
    expect(fastRuns([], 0, 10, 1).visited).toBe(0);
    expect(fastRuns(depth(50, 3), 1e6, 1e6 + 1, 1).visited).toBe(0);
  });
});
