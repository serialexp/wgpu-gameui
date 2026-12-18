import { describe, expect, test } from "vitest";
import { lintSource, lintTree } from "./lint-ports-lib.ts";
import { PACKAGE_SRC_DIR } from "./paths.ts";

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

  test("the package has no traps", () => {
    expect(lintTree(PACKAGE_SRC_DIR)).toEqual([]);
  });
});
