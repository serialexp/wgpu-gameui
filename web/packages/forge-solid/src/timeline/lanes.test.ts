// Which key a press grabs, and the selection the model keeps.
import { describe, expect, test } from "vitest";
import { centreOf, keyAt } from "./lanes.ts";
import { inSel, type KeySel, keysAt, makeRow, selFrom, selOf, selSize, sortedOf, type TimelineTrack } from "./model.ts";

const k = (...ts: number[]) => ts.map((t) => ({ t }));
const at = (keys: { t: number }[], x: number, ppf: number, sel: number[] = []) => keyAt(keys, x, ppf, [new Set(sel)])?.t;

describe("keyAt", () => {
  test("grabs a key within 6 px of its centre", () => {
    const keys = k(5, 20);
    const c = centreOf(5, 6);
    expect(at(keys, c, 6)).toBe(5);
    expect(at(keys, c - 6, 6)).toBe(5);
    expect(at(keys, c + 6, 6)).toBe(5);
    expect(at(keys, c + 6.1, 6)).toBeUndefined();
    expect(at([], c, 6)).toBeUndefined();
  });

  test("of close keys, the nearest: a press on a key's centre always grabs that key", () => {
    const keys = k(1, 2, 3, 4, 5, 6);
    for (const ppf of [1, 2, 6]) for (const { t } of keys) expect(at(keys, centreOf(t, ppf), ppf)).toBe(t);
  });

  test("of keys on one pixel, the one drawn: a selected one, else the last", () => {
    // Four frames a pixel: 6 to 9 share one.
    const keys = k(6, 7, 8, 9);
    const x = Math.round(centreOf(7, 0.25));
    expect(at(keys, x, 0.25)).toBe(9);
    expect(at(keys, x, 0.25, [7])).toBe(7);
    expect(at(keys, x, 0.25, [7, 8])).toBe(8);
  });
});

describe("selection", () => {
  const tracks: TimelineTrack[] = [
    { id: "a", label: "A", keys: k(0, 10) },
    { id: "b", label: "B", keys: k(10, 20) },
  ];
  const group = makeRow({ id: "g", label: "G", group: true }, 0, { srcs: tracks.map((t) => t.keys) }, tracks, true);

  test("a changed selection leaves the one it came from alone, and forgets empty tracks", () => {
    const base: KeySel = new Map([["a", new Set([0, 10])]]);
    const next = selFrom(base);
    next.delete("a", 0);
    next.add("b", 20);
    expect(selSize(base)).toBe(2);
    expect([...next.done()].map(([id, ts]) => [id, [...ts]])).toEqual([
      ["a", [10]],
      ["b", [20]],
    ]);
    next.delete("a", 10);
    expect(next.done().has("a")).toBe(false);
    expect(base.get("a")?.size).toBe(2);
  });

  test("a summary key stands for its children's keys at that frame", () => {
    expect(group.keys.map((x) => x.t)).toEqual([0, 10, 20]);
    expect(keysAt(group, 10)).toEqual([
      ["a", 10],
      ["b", 10],
    ]);
    expect(keysAt(group, 20)).toEqual([["b", 20]]);
    const sets = selOf(group, new Map([["b", new Set([20])]]));
    expect([0, 10, 20].map((t) => inSel(sets, t))).toEqual([false, false, true]);
  });

  test("keys in order are used as they are; others are sorted in a copy", () => {
    const sorted = k(1, 2);
    expect(sortedOf(sorted)).toBe(sorted);
    const mixed = k(2, 1);
    expect(sortedOf(mixed).map((x) => x.t)).toEqual([1, 2]);
    expect(mixed[0].t).toBe(2);
  });
});
