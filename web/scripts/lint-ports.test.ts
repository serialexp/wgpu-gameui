import { describe, expect, test } from "vitest";
import { definedTokens, lintSource, lintTree, packageTokens, publishedTokens } from "./lint-ports-lib.ts";
import { PACKAGE_DIR, PACKAGE_SRC_DIR } from "./paths.ts";

const rules = (source: string) => lintSource("x.tsx", source).map((f) => `${f.line}:${f.rule}`);

describe("lint-ports", () => {
  test("renamed React attributes are found on any element", () => {
    expect(rules('<div className="a" />\n<label htmlFor="b" />\n<Key onDoubleClick={go} />')).toEqual([
      "1:className",
      "2:htmlFor",
      "3:onDoubleClick",
    ]);
  });

  test("onChange is flagged on native fields only, even after an arrow function", () => {
    const source = [
      "<input value={v()} onFocus={(e) => e.target.select()} onChange={(e) => set(e.target.value)} />",
      "<Slider onChange={setValue} />",
      "<select\n  onChange={pick}>",
      "<textarea onInput={(e) => set(e.target.value)} />",
    ].join("\n");
    expect(rules(source)).toEqual(["1:onChange", "4:onChange"]);
  });

  test("the Solid spellings pass", () => {
    expect(rules('<div class="a" onDblClick={go}><label for="b" /><input onInput={go} /></div>')).toEqual([]);
  });

  test("tokens: defined ones pass, misspelt ones don't, templates need a prefix match", () => {
    const tokens = definedTokens(":root { --key-face: #222; --accent-key-hover-top:#fff; }");
    const source = [
      'background: "var(--key-face)"',
      'color: "var(--key-fase)"',
      "x: `var(--accent-key${k}-top)`",
      "y: `var(--danger-key${k}-top)`",
    ].join("\n");
    expect(lintSource("x.tsx", source, tokens).map((f) => `${f.line}:${f.message}`)).toEqual([
      "2:--key-fase is defined by no sheet and published by no port",
      "4:--danger-key… is defined by no sheet and published by no port",
    ]);
  });

  test("upstream's fallback-only tokens pass only with their fallback", () => {
    const tokens = definedTokens(":root { --key-face: #222; }");
    const source = [
      'background: "var(--surface-well, #07090b)"',
      'background: "var(--surface-well)"',
      'z: "var(--z-modal , 50)"',
      'c: "var(--warn-txt, red)"',
    ].join("\n");
    expect(lintSource("x.tsx", source, tokens).map((f) => `${f.line}:${f.message}`)).toEqual([
      "2:--surface-well is defined by no sheet and published by no port",
      "4:--warn-txt is defined by no sheet and published by no port",
    ]);
  });

  test("tokens a port publishes in an inline style count as defined", () => {
    const published = publishedTokens(`style={sx({ overflowY: "auto", "--scroll-gutter": "13px", '--b': 0 })}`);
    expect([...published]).toEqual(["--scroll-gutter", "--b"]);
    expect(publishedTokens('padding: "var(--scroll-gutter, 0px)"').size).toBe(0);
  });

  test("the package has no traps and reads no undefined token", () => {
    const tokens = packageTokens(PACKAGE_DIR);
    expect(tokens.has("--key-face")).toBe(true);
    expect(tokens.has("--surface-glass")).toBe(true);
    expect(tokens.has("--scroll-gutter")).toBe(false);
    expect(lintTree(PACKAGE_SRC_DIR, tokens)).toEqual([]);
  });
});
