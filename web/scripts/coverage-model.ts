// The coverage index's model: every manifest component with its state in the
// Rust gallery (from its coverage.json) and in the web gallery (from the
// stories' claims). Pure, so `pnpm coverage` and the gallery's coverage page
// compute the same table. See docs/design/forge-web.md, "Coverage index".

export interface CoverageManifest {
  digest: string;
  categories: readonly { id: string; name: string }[];
  components: readonly { id: string; name: string; category: string; source: string }[];
}

/** The Rust gallery's `coverage.json` (crates/core/tests/widget_gallery.rs). */
export interface RustReport {
  manifestDigest: string;
  gitRev: string;
  themes: string[];
  ids: Record<string, { sections: string[]; images: string[] }>;
}

/** What is known of the Rust gallery's last run. */
export type RustRun =
  | { kind: "current"; gitRev: string; themes: string[]; modified?: string }
  | { kind: "stale"; gitRev: string; modified?: string }
  | { kind: "absent"; reason: string };

export type RustCell =
  | { state: "covered"; sections: string[]; images: string[] }
  | { state: "missing" }
  | { state: "no-report" };

export type WebCell = { state: "covered"; stories: string[] } | { state: "missing" };

export interface CoverageRow {
  id: string;
  name: string;
  /** The category's display name. */
  category: string;
  source: string;
  wgpu: RustCell;
  web: WebCell;
}

export interface Coverage {
  run: RustRun;
  rows: CoverageRow[];
  totals: {
    components: number;
    /** Covered in the Rust gallery; undefined without a current report. */
    wgpu: number | undefined;
    web: number;
  };
}

/** A story file and the manifest ids it claims. */
export interface StoryClaims {
  path: string;
  claims: readonly string[];
}

/** What the Rust gallery's run says, judged against `manifest`. */
export function rustRun(
  manifest: CoverageManifest,
  report: RustReport | undefined,
  modified: string | undefined,
  absentReason: string,
): RustRun {
  if (!report) return { kind: "absent", reason: absentReason };
  if (report.manifestDigest !== manifest.digest) return { kind: "stale", gitRev: report.gitRev, modified };
  return { kind: "current", gitRev: report.gitRev, themes: report.themes, modified };
}

/** The coverage of every manifest component, in manifest order. */
export function coverage(
  manifest: CoverageManifest,
  report: RustReport | undefined,
  modified: string | undefined,
  stories: readonly StoryClaims[],
  absentReason = "no coverage.json",
): Coverage {
  const run = rustRun(manifest, report, modified, absentReason);
  const categoryName = new Map(manifest.categories.map((category) => [category.id, category.name]));
  const claimedBy = new Map<string, string[]>();
  for (const story of stories) {
    for (const id of story.claims) claimedBy.set(id, [...(claimedBy.get(id) ?? []), story.path]);
  }
  const rows = manifest.components.map((component): CoverageRow => {
    const drawn = run.kind === "current" ? report?.ids[component.id] : undefined;
    const wgpu: RustCell =
      run.kind !== "current"
        ? { state: "no-report" }
        : drawn
          ? { state: "covered", sections: drawn.sections, images: drawn.images }
          : { state: "missing" };
    const storyPaths = claimedBy.get(component.id);
    return {
      id: component.id,
      name: component.name,
      category: categoryName.get(component.category) ?? component.category,
      source: component.source,
      wgpu,
      web: storyPaths ? { state: "covered", stories: storyPaths } : { state: "missing" },
    };
  });
  const count = (covered: (row: CoverageRow) => boolean) => rows.filter(covered).length;
  return {
    run,
    rows,
    totals: {
      components: rows.length,
      wgpu: run.kind === "current" ? count((row) => row.wgpu.state === "covered") : undefined,
      web: count((row) => row.web.state === "covered"),
    },
  };
}

/** One line on the Rust gallery's run. */
export function describeRun(run: RustRun): string {
  const when = (modified?: string) => (modified ? `, drawn ${modified.slice(0, 16).replace("T", " ")}` : "");
  switch (run.kind) {
    case "current":
      return `Rust gallery: revision ${run.gitRev.slice(0, 9)}${when(run.modified)}, themes ${run.themes.join(", ")}`;
    case "stale":
      return `Rust gallery: no report for this manifest (the last run, revision ${run.gitRev.slice(0, 9)}${when(run.modified)}, drew another one); rerun the widget gallery`;
    case "absent":
      return `Rust gallery: no report (${run.reason}); run the widget gallery`;
  }
}

const CELL = { covered: "covered", missing: "missing", "no-report": "no report" } as const;

/** The table `pnpm coverage` prints. */
export function formatTable(result: Coverage): string {
  const { rows, totals } = result;
  const width = Math.max("component".length, ...rows.map((row) => row.id.length));
  const line = (a: string, b: string, c: string) => `${a.padEnd(width)}  ${b.padEnd(9)}  ${c}`;
  const wgpu = totals.wgpu === undefined ? "no report" : `${totals.wgpu}/${totals.components}`;
  return [
    describeRun(result.run),
    `wgpu ${wgpu}, web ${totals.web}/${totals.components}`,
    "",
    line("component", "wgpu", "web"),
    ...rows.map((row) => line(row.id, CELL[row.wgpu.state], CELL[row.web.state])),
    "",
  ].join("\n");
}
