// The cursor set against the generated token sheet (read raw, which only the browser project serves).

import { describe, expect, test } from "vitest";
import tokensCss from "../../styles/tokens.css?raw";
import { ForgeCursors } from "./Cursor.tsx";

describe("ForgeCursors", () => {
  test("css() matches every generated --cursor-* token, and the set is the same", () => {
    const tokens = new Map(
      Array.from(tokensCss.matchAll(/--cursor-([\w-]+):\s*([^;]+);/g), (m) => [m[1], m[2].trim()] as const),
    );
    // The sheet adds a plain `none` beside the drawn set.
    expect(tokens.get("none")).toBe("none");
    tokens.delete("none");
    expect([...tokens.keys()].sort()).toEqual([...ForgeCursors.names].sort());
    for (const n of ForgeCursors.names) expect(ForgeCursors.css(n), n).toBe(tokens.get(n));
  });

  test("each value is a cursor Chromium accepts", () => {
    const el = document.createElement("div");
    for (const n of ForgeCursors.names) {
      el.style.cursor = "";
      el.style.cursor = ForgeCursors.css(n, "#ff8800");
      expect(el.style.cursor, n).not.toBe("");
    }
  });
});
