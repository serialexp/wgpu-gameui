import { describe, expect, test } from "vitest";
import { hyphenate, sx } from "./sx.ts";

describe("sx", () => {
  test("names are hyphenated as React does", () => {
    expect(hyphenate("backgroundColor")).toBe("background-color");
    expect(hyphenate("MozTransition")).toBe("-moz-transition");
    expect(hyphenate("msTransition")).toBe("-ms-transition");
    expect(hyphenate("WebkitFontSmoothing")).toBe("-webkit-font-smoothing");
    expect(sx({ borderTopLeftRadius: "2px", "margin-top": "1px" })).toEqual({
      "border-top-left-radius": "2px",
      "margin-top": "1px",
    });
  });

  test("numbers get px except unitless and custom properties", () => {
    expect(
      sx({
        width: 12,
        marginLeft: -3.5,
        opacity: 0.5,
        zIndex: 3,
        flexGrow: 1,
        lineHeight: 1.2,
        fontWeight: 600,
        WebkitLineClamp: 2,
        "line-height": 1.5,
        "--gap": 4,
        top: 0,
      }),
    ).toEqual({
      width: "12px",
      "margin-left": "-3.5px",
      opacity: "0.5",
      "z-index": "3",
      "flex-grow": "1",
      "line-height": "1.5",
      "font-weight": "600",
      "-webkit-line-clamp": "2",
      "--gap": "4",
      top: "0",
    });
  });

  test("empty values drop the property, later styles win", () => {
    expect(
      sx(
        { color: "red", padding: 4, border: "1px solid", display: "flex" },
        false,
        undefined,
        { color: null, padding: false, border: "", display: " grid " },
      ),
    ).toEqual({ display: "grid" });
  });

  test("custom properties are passed through, strings trimmed", () => {
    expect(sx({ "--Accent": " var(--x) ", background: "var(--key-face)" })).toEqual({
      "--Accent": "var(--x)",
      background: "var(--key-face)",
    });
  });
});
