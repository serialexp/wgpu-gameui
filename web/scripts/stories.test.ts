import { readFileSync } from "node:fs";
import { describe, expect, test } from "vitest";
import { join } from "node:path";
import type { Manifest } from "./manifest-lib.ts";
import { MANIFEST_PATH, PACKAGE_SRC_DIR, PENDING_PATH } from "./paths.ts";
import {
  exportedNames,
  exportsWithoutStories,
  pendingProblems,
  readStories,
  storyClaims,
  storyProblems,
  unported,
} from "./stories-lib.ts";

const manifest: Manifest = JSON.parse(readFileSync(MANIFEST_PATH, "utf8"));

describe("stories", () => {
  // The gate: a story claims only components the manifest has.
  test("every story claims manifest ids", () => {
    expect(storyProblems(readStories(), manifest)).toEqual([]);
  });

  // The gate: every Forge component the package exports has a story.
  test("every exported component has a story", () => {
    const index = join(PACKAGE_SRC_DIR, "index.ts");
    const exported = exportedNames(index, readFileSync(index, "utf8"));
    expect(exported).toContain("ThemeRoot");
    expect(exportsWithoutStories(exported, readStories(), manifest)).toEqual([]);
  });

  // The completion gate: every manifest id has an export and a story, apart
  // from the ids web/pending.json lists, and it lists exactly those.
  test("pending.json lists exactly the unported ids", () => {
    const index = join(PACKAGE_SRC_DIR, "index.ts");
    const exported = exportedNames(index, readFileSync(index, "utf8"));
    const pending: string[] = JSON.parse(readFileSync(PENDING_PATH, "utf8")).pending;
    expect(pendingProblems(pending, unported(exported, readStories(), manifest))).toEqual([]);
  });

  test("an id is ported only with both an export and a story", () => {
    const component = (name: string) => ({ id: `keys/${name}`, name, category: "keys", source: `keys/${name}.jsx` });
    const small = {
      digest: "x",
      categories: [{ id: "keys", name: "Keys" }],
      components: [component("Key"), component("Icon"), component("Keycap")],
    };
    const stories = [{ path: "keys/Key.story.tsx", claims: ["keys/Key", "keys/Keycap"] }];
    expect(unported(["Key", "Icon"], stories, small)).toEqual(["keys/Icon", "keys/Keycap"]);
  });

  test("pending problems: a ported id listed, an unported id missing, the wrong order", () => {
    expect(pendingProblems(["a", "b"], ["a", "b"])).toEqual([]);
    expect(pendingProblems(["a", "b"], ["b"])).toEqual(["a has an export and a story: remove it from web/pending.json"]);
    expect(pendingProblems(["b"], ["a", "b"])).toEqual([
      "a has no export or no story, and web/pending.json doesn't list it",
    ]);
    expect(pendingProblems(["b", "a"], ["a", "b"])).toEqual([
      "web/pending.json must list its ids once each, in manifest order",
    ]);
    expect(pendingProblems(["a", "a", "b"], ["a", "b"])).toEqual([
      "web/pending.json must list its ids once each, in manifest order",
    ]);
  });

  test("exports are read from every export form, types left out", () => {
    const text = [
      'export { Key, type KeyProps, Keycap as Cap } from "./keys/Key.tsx";',
      'export type { Tone } from "./keys/tone.ts";',
      "export function Spinner() {}",
      "export const Badge = () => null, other = 1;",
      "export interface Ignored {}",
      "function Private() {}",
    ].join("\n");
    expect(exportedNames("index.ts", text)).toEqual(["Key", "Cap", "Spinner", "Badge", "other"]);
    expect(() => exportedNames("index.ts", 'export * from "./x.ts";')).toThrow(/name the exports/);
  });

  test("an exported component without a story is a problem, a foundation export is not", () => {
    const stories = [{ path: "keys/Key.story.tsx", claims: ["keys/Key"] }];
    expect(exportsWithoutStories(["Key", "Keycap", "ThemeRoot", "sx"], stories, manifest)).toEqual([
      "Keycap (keys/Keycap) is exported but no story claims it",
    ]);
  });

  test("claims are read from the literal export, with or without `as const`", () => {
    expect(storyClaims("a.story.tsx", 'export const claims = ["keys/Key", "keys/Keycap"];\nexport default () => <b />;')).toEqual([
      "keys/Key",
      "keys/Keycap",
    ]);
    expect(storyClaims("b.story.tsx", 'export const claims = ["keys/Key"] as const;')).toEqual(["keys/Key"]);
  });

  test("a claim that can't be read statically is an error", () => {
    expect(() => storyClaims("c.story.tsx", "export default () => <b />;")).toThrow(/no `export const claims/);
    expect(() => storyClaims("d.story.tsx", "const ids = ['keys/Key'];\nexport const claims = ids;")).toThrow(
      /array literal/,
    );
    expect(() => storyClaims("e.story.tsx", "export const claims = [`keys/${name}`];")).toThrow(/string literal/);
    expect(() => storyClaims("f.story.tsx", "export const claims = [];")).toThrow(/at least one/);
    expect(() => storyClaims("g.story.tsx", "export const claims = ['keys/Key', 'keys/Key'];")).toThrow(/twice/);
  });

  test("an id the manifest doesn't have is a problem", () => {
    expect(storyProblems([{ path: "x.story.tsx", claims: ["keys/Key", "keys/Nope"] }], manifest)).toEqual([
      "x.story.tsx claims keys/Nope, which the manifest doesn't have",
    ]);
  });
});
