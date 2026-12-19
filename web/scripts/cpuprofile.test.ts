import { describe, expect, test } from "vitest";
import { type CpuProfile, decodeMap, frameKey, inlineMap, originalPosition, remap, report, summarise } from "./cpuprofile.ts";

const frame = (functionName: string, url = "", lineNumber = 0) => ({ functionName, url, lineNumber, columnNumber: 0 });

// root → main → { a → a (recursion), b }, plus idle.
const profile: CpuProfile = {
  startTime: 0,
  endTime: 100,
  nodes: [
    { id: 1, callFrame: frame("(root)"), children: [2, 6] },
    { id: 2, callFrame: frame("main", "http://localhost:5173/src/x.ts?v=1", 9), children: [3, 5] },
    { id: 3, callFrame: frame("a", "http://localhost:5173/src/x.ts", 19), children: [4] },
    { id: 4, callFrame: frame("a", "http://localhost:5173/src/x.ts", 19) },
    { id: 5, callFrame: frame("b") },
    { id: 6, callFrame: frame("(idle)") },
  ],
  // Each sample lasts until the next: 2 ms in main, 3 in the inner a, 1 in the outer a, 4 in b,
  // 5 idle; the last sample has no successor and counts nothing.
  samples: [2, 4, 3, 5, 6, 5],
  timeDeltas: [0, 2000, 3000, 1000, 4000, 5000],
};

describe("summarise", () => {
  const fns = summarise(profile);
  const get = (name: string) => fns.find((f) => f.key.startsWith(`${name} `) || f.key === name);

  test("self time is the samples whose leaf is the function", () => {
    expect(get("main")?.self).toBe(2);
    expect(get("a")?.self).toBe(4);
    expect(get("b")?.self).toBe(4);
  });

  test("total time counts a sample once per function, recursion included", () => {
    expect(get("a")?.total).toBe(4);
    expect(get("main")?.total).toBe(10);
  });

  test("idle and root are left out, and the busiest self time comes first", () => {
    expect(fns.map((f) => f.key)).not.toContain("(idle)");
    expect(fns.map((f) => f.key)).not.toContain("(root)");
    expect(fns[0].self).toBe(4);
    expect(fns.at(-1)?.key.startsWith("main")).toBe(true);
  });
});

test("frameKey drops the origin and query and numbers lines from 1", () => {
  expect(frameKey(frame("main", "http://localhost:5173/src/x.ts?v=1", 9))).toBe("main /src/x.ts:10");
  expect(frameKey(frame("", "", 0))).toBe("(anonymous)");
});

test("report lists both orders", () => {
  const text = report(summarise(profile), 2);
  const [selfPart, totalPart] = text.split("by total time:");
  expect(selfPart.split("\n").filter((l) => l.includes("/src/") || l.endsWith(" b"))).toHaveLength(2);
  expect(totalPart.split("\n")[2]).toContain("main /src/x.ts:10");
});

describe("source maps", () => {
  // Line 0: column 0 → a.ts 0:0, column 4 → a.ts 0:4. Line 1: column 0 → a.ts 1:4.
  // Line 2: "AAAgB" keeps a.ts line 1 and adds 16 to the column ("gB" is a continuation
  // digit). Line 3: "ACAD" moves to source 1 (b.ts) and back one column, to 19.
  const m = decodeMap({ sources: ["a.ts", "b.ts"], mappings: "AAAA,IAAI;AACA;AAAgB;ACAD" });

  test("decodes VLQ runs, relative across lines except the generated column", () => {
    expect(originalPosition(m, 0, 2)).toEqual({ source: "a.ts", line: 0, column: 0 });
    expect(originalPosition(m, 0, 5)).toEqual({ source: "a.ts", line: 0, column: 4 });
    expect(originalPosition(m, 1, 0)).toEqual({ source: "a.ts", line: 1, column: 4 });
    expect(originalPosition(m, 2, 0)).toEqual({ source: "a.ts", line: 1, column: 20 });
    expect(originalPosition(m, 3, 9)).toEqual({ source: "b.ts", line: 1, column: 19 });
    expect(originalPosition(m, 7, 0)).toBeNull();
  });

  test("reads the inline map a served module ends with", () => {
    const json = JSON.stringify({ version: 3, sources: ["a.ts"], mappings: "AAAA;AACA" });
    const code = `x();\ny();\n//# sourceMappingURL=data:application/json;base64,${Buffer.from(json).toString("base64")}\n`;
    expect(originalPosition(inlineMap(code) as NonNullable<ReturnType<typeof inlineMap>>, 1, 0)?.line).toBe(1);
    expect(inlineMap("x();")).toBeNull();
  });

  test("remap moves a frame to its original line and leaves unmapped frames alone", () => {
    const url = "http://localhost:5173/src/x.ts";
    const p = remap(profile, new Map([[url, m]]));
    const main = p.nodes.find((n) => n.callFrame.functionName === "main");
    const a = p.nodes.find((n) => n.callFrame.functionName === "a");
    // main's url has a query string, so no map matches it; a sits at generated 19:0 → no line 19.
    expect(main?.callFrame.lineNumber).toBe(9);
    expect(a?.callFrame.lineNumber).toBe(19);
    const moved = remap({ ...profile, nodes: [{ id: 1, callFrame: frame("f", url, 1) }] }, new Map([[url, m]]));
    expect(moved.nodes[0].callFrame).toMatchObject({ lineNumber: 1, columnNumber: 4 });
  });
});
