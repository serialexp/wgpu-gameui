import { describe, expect, test } from "vitest";
import { type CoverageManifest, coverage, describeRun, formatTable, type RustReport } from "./coverage-model.ts";

const manifest: CoverageManifest = {
  digest: "d1",
  categories: [
    { id: "keys", name: "Keys" },
    { id: "hud", name: "HUD" },
  ],
  components: [
    { id: "keys/Key", name: "Key", category: "keys", source: "components/keys/Key.jsx" },
    { id: "keys/Keycap", name: "Keycap", category: "keys", source: "components/keys/Keycap.jsx" },
    { id: "hud/StatBar", name: "StatBar", category: "hud", source: "components/hud/StatBar.jsx" },
  ],
};

const report: RustReport = {
  manifestDigest: "d1",
  gitRev: "0123456789abcdef",
  themes: ["overlay", "forge"],
  ids: { "keys/Key": { sections: ["keys/Key"], images: ["overlay/keys/Key.png", "forge/keys/Key.png"] } },
};

const stories = [
  { path: "keys/Keycap.story.tsx", claims: ["keys/Keycap"] },
  { path: "keys/Both.story.tsx", claims: ["keys/Keycap", "hud/StatBar"] },
];

describe("coverage", () => {
  test("joins the Rust report and the stories per manifest component, in manifest order", () => {
    const result = coverage(manifest, report, "2026-12-18T10:00:00.000Z", stories);
    expect(result.run).toEqual({
      kind: "current",
      gitRev: "0123456789abcdef",
      themes: ["overlay", "forge"],
      modified: "2026-12-18T10:00:00.000Z",
    });
    expect(result.rows.map((row) => [row.id, row.category, row.wgpu.state, row.web.state])).toEqual([
      ["keys/Key", "Keys", "covered", "missing"],
      ["keys/Keycap", "Keys", "missing", "covered"],
      ["hud/StatBar", "HUD", "missing", "covered"],
    ]);
    expect(result.rows[0].wgpu).toEqual({
      state: "covered",
      sections: ["keys/Key"],
      images: ["overlay/keys/Key.png", "forge/keys/Key.png"],
    });
    expect(result.rows[1].web).toEqual({
      state: "covered",
      stories: ["keys/Keycap.story.tsx", "keys/Both.story.tsx"],
    });
    expect(result.totals).toEqual({ components: 3, wgpu: 1, web: 2 });
  });

  test("a report for another manifest is no report, not missing components", () => {
    const result = coverage(manifest, { ...report, manifestDigest: "d0" }, undefined, stories);
    expect(result.run).toEqual({ kind: "stale", gitRev: "0123456789abcdef", modified: undefined });
    expect(result.rows.every((row) => row.wgpu.state === "no-report")).toBe(true);
    expect(result.totals.wgpu).toBeUndefined();
    expect(describeRun(result.run)).toContain("no report for this manifest");
  });

  test("without a report every Rust cell is no report, with the reason", () => {
    const result = coverage(manifest, undefined, undefined, [], "no coverage.json here");
    expect(result.run).toEqual({ kind: "absent", reason: "no coverage.json here" });
    expect(result.rows.map((row) => row.wgpu.state)).toEqual(["no-report", "no-report", "no-report"]);
    expect(result.totals).toEqual({ components: 3, wgpu: undefined, web: 0 });
    expect(describeRun(result.run)).toBe("Rust gallery: no report (no coverage.json here); run the widget gallery");
  });

  test("the table has a line per component and both totals", () => {
    const table = formatTable(coverage(manifest, report, undefined, stories));
    expect(table.split("\n")).toEqual([
      "Rust gallery: revision 012345678, themes overlay, forge",
      "wgpu 1/3, web 2/3",
      "",
      "component    wgpu       web",
      "keys/Key     covered    missing",
      "keys/Keycap  missing    covered",
      "hud/StatBar  missing    covered",
      "",
    ]);
  });
});
