import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, test } from "vitest";
import { buildCssModule, inline } from "./css-module-lib.ts";
import { CSS_MODULE_PATH, PACKAGE_DIR } from "./paths.ts";

function fixture(files: Record<string, string>): string {
  const dir = mkdtempSync(join(tmpdir(), "forge-css-"));
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(join(dir, path, ".."), { recursive: true });
    writeFileSync(join(dir, path), text);
  }
  return dir;
}

describe("css-module", () => {
  test("is what `pnpm css-module` generates", () => {
    expect(readFileSync(CSS_MODULE_PATH, "utf8")).toBe(buildCssModule(PACKAGE_DIR));
  });

  test("imports are inlined in order and asset URLs become joins", () => {
    const dir = fixture({
      "styles/all.css": '@import url("./a.css");\n@import url("../assets/x/b.css");\n.c{}',
      "styles/a.css": ".a{src:url('../assets/fonts/a.woff2')}\n",
      "assets/x/b.css": '.b{src:url("./B.woff2") format("woff2")}\n',
    });
    const pieces = inline(dir, "styles/all.css");
    expect(pieces.join("BASE/")).toBe(
      '.a{src:url("BASE/fonts/a.woff2")}\n.b{src:url("BASE/x/B.woff2") format("woff2")}\n.c{}',
    );
  });

  test("data URIs, even with parentheses inside, are left alone", () => {
    const dir = fixture({
      "styles/c.css": ':root{--c:url("data:image/svg+xml,%3Cg transform=(1 2)%3E") 4 4, default}',
    });
    expect(inline(dir, "styles/c.css")).toEqual([
      ':root{--c:url("data:image/svg+xml,%3Cg transform=(1 2)%3E") 4 4, default}',
    ]);
  });

  test("a URL outside assets/ is an error", () => {
    const dir = fixture({ "styles/d.css": ".d{background:url(../src/x.png)}" });
    expect(() => inline(dir, "styles/d.css")).toThrow(/not under assets/);
  });
});
