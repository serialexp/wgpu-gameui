import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { UPSTREAM_DIR } from "./paths.ts";
import { checkSnapshot, readSnapshot, writeSnapshot } from "./snapshot.ts";

describe("forge/upstream", () => {
  it("matches SNAPSHOT.toml exactly: no file missing, extra or changed", () => {
    expect(checkSnapshot(UPSTREAM_DIR)).toEqual({ missing: [], extra: [], changed: [] });
  });

  it("records where it came from", () => {
    const snapshot = readSnapshot(UPSTREAM_DIR);
    expect(snapshot.artifact).toMatch(/^https:\/\/claude\.ai\/artifact\/\w+$/);
    expect(snapshot.version).toMatch(/^\d+-\d+$/);
    expect(snapshot.date).toMatch(/^\d{4}-\d{2}-\d{2}$/);
  });
});

describe("checkSnapshot", () => {
  let dir: string | undefined;
  afterEach(() => {
    if (dir) rmSync(dir, { recursive: true, force: true });
    dir = undefined;
  });

  it("finds missing, extra and changed files", () => {
    dir = mkdtempSync(join(tmpdir(), "forge-snapshot-"));
    mkdirSync(join(dir, "components/keys"), { recursive: true });
    writeFileSync(join(dir, "tokens.css"), ":root {}\n");
    writeFileSync(join(dir, "components/keys/Key.jsx"), "export function Key() {}\n");
    writeFileSync(join(dir, "gone.css"), "\n");
    writeSnapshot(dir, { artifact: "https://claude.ai/artifact/x", version: "1-2", date: "2026-12-18" });
    expect(checkSnapshot(dir)).toEqual({ missing: [], extra: [], changed: [] });

    rmSync(join(dir, "gone.css"));
    writeFileSync(join(dir, "new.css"), "\n");
    writeFileSync(join(dir, "components/keys/Key.jsx"), "export function Key(props) {}\n");
    expect(checkSnapshot(dir)).toEqual({
      missing: ["gone.css"],
      extra: ["new.css"],
      changed: ["components/keys/Key.jsx"],
    });
  });
});
