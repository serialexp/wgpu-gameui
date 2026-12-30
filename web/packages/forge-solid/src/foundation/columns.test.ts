import { describe, expect, test } from "vitest";
import { balanceColumns, columnFit, lineCount } from "./columns.ts";

const cols = (h: number[], n: number) => [...balanceColumns(h, n)];

describe("columnFit", () => {
  test("fits as many columns as CSS column-width does, and shares out the rest", () => {
    expect(columnFit(694, 208, 20)).toEqual({ count: 3, width: 218 });
    expect(columnFit(435, 208, 20)).toEqual({ count: 1, width: 435 });
    expect(columnFit(436, 208, 20)).toEqual({ count: 2, width: 208 });
    expect(columnFit(100, 208, 20)).toEqual({ count: 1, width: 100 });
  });
});

describe("balanceColumns", () => {
  test("keeps the order and makes the tallest column as low as it can be", () => {
    expect(cols([10, 10, 10, 10], 2)).toEqual([0, 0, 1, 1]);
    // 30 | 10+10+10: any other split is taller.
    expect(cols([30, 10, 10, 10], 2)).toEqual([0, 1, 1, 1]);
    // Average 25 doesn't fit two columns; 30 does.
    expect(cols([20, 10, 20], 2)).toEqual([0, 0, 1]);
  });

  test("never splits a block, so one tall block sets the height", () => {
    expect(cols([100, 10, 10], 3)).toEqual([0, 1, 1]);
    expect(cols([10, 100, 10], 3)).toEqual([0, 1, 2]);
  });

  test("uses fewer columns than there are when there are fewer blocks", () => {
    expect(cols([10], 3)).toEqual([0]);
    expect(cols([], 3)).toEqual([]);
    expect(cols([10, 20, 30], 1)).toEqual([0, 0, 0]);
  });
});

describe("lineCount", () => {
  const w = (s: string) => s.length;
  test("wraps greedily at spaces and hyphens; a word too long stays on its own line", () => {
    expect(lineCount("one two", 7, w)).toBe(1);
    expect(lineCount("one two", 6, w)).toBe(2);
    expect(lineCount("aa bb cc dd", 5, w)).toBe(2);
    expect(lineCount("left-right", 6, w)).toBe(2);
    expect(lineCount("extraordinarily", 6, w)).toBe(1);
    expect(lineCount("an extraordinarily big", 6, w)).toBe(3);
  });
});
