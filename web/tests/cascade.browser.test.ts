// The cascade of the generated theme files and static sheets, in a real
// browser: theme and density switches, Overlay's two levers, presets, scoped
// theme roots. Every case runs with the sheets loaded in two opposite orders,
// since the cascade layers, not import order, are meant to decide.
// See docs/design/forge-web.md, "Cascade".

import { afterEach, describe, expect, test } from "vitest";
import forgeCss from "../packages/forge-solid/themes/forge.css?raw";
import overlayCss from "../packages/forge-solid/themes/overlay.css?raw";
import tokensCss from "../packages/forge-solid/styles/tokens.css?raw";

// A preset in the generator's form: its layer and selector are what matter.
const presetCss = `@layer forge.base, forge.static, forge.theme, forge.overlay, forge.density;
@layer forge.theme {
[data-theme="ember"] {
  --accent: oklch(0.7 0.15 30);
  --switch-w: 40px;
}
}`;

const ORDERS: Record<string, string[]> = {
  "static sheets first": [tokensCss, forgeCss, overlayCss, presetCss],
  "static sheets last": [presetCss, overlayCss, forgeCss, tokensCss],
};

const root = document.documentElement;
let mounted: Element[] = [];

function load(sheets: string[]) {
  for (const css of sheets) {
    const style = document.createElement("style");
    style.textContent = css;
    document.head.append(style);
    mounted.push(style);
  }
}

afterEach(() => {
  for (const node of mounted) node.remove();
  mounted = [];
  for (const name of ["data-theme", "data-theme-base", "data-density", "style"]) {
    root.removeAttribute(name);
  }
});

/** The value a generated sheet gives `name`. */
function declared(css: string, name: string): string {
  const match = css.match(new RegExp(`\\s${name}: ([^;]+);`));
  if (!match) throw new Error(`${name} is not in the sheet`);
  return match[1];
}

function element(parent: Element, attributes: Record<string, string> = {}): HTMLElement {
  const el = document.createElement("div");
  for (const [name, value] of Object.entries(attributes)) el.setAttribute(name, value);
  parent.append(el);
  mounted.push(el);
  return el;
}

function themed(parent: Element, slug: string, base: string, extra: Record<string, string> = {}) {
  return element(parent, { "data-theme": slug, "data-theme-base": base, ...extra });
}

/** `colour` as the browser resolves it inside `parent`. */
function colour(expression: string, parent: Element = document.body): string {
  const probe = element(parent);
  probe.style.color = expression;
  const resolved = getComputedStyle(probe).color;
  probe.remove();
  return resolved;
}

/** The colour of the outline `--focus-ring` draws inside `parent`. */
function focusRing(parent: Element): string {
  const probe = element(parent);
  probe.style.outline = "var(--focus-ring)";
  const resolved = getComputedStyle(probe).outlineColor;
  probe.remove();
  return resolved;
}

function token(el: Element, name: string): string {
  return getComputedStyle(el).getPropertyValue(name).trim();
}

const forgeAccent = declared(forgeCss, "--accent");
const overlayAccent = declared(overlayCss, "--accent");

describe.each(Object.entries(ORDERS))("with the %s", (_, sheets) => {
  test("Forge holds at a root with no attributes", () => {
    load(sheets);
    expect(colour("var(--accent)")).toBe(colour(forgeAccent));
    expect(token(root, "--text-body")).toBe(declared(forgeCss, "--text-body"));
    expect(focusRing(document.body)).toBe(colour(forgeAccent));
  });

  test("switching to Overlay brings its values and live derivations", () => {
    load(sheets);
    root.setAttribute("data-theme", "overlay");
    root.setAttribute("data-theme-base", "overlay");
    expect(colour("var(--accent)")).toBe(colour(overlayAccent));
    expect(token(root, "--text-body")).toBe(declared(overlayCss, "--text-body"));
    // Forge's generated --accent-tick matches this root too; Overlay's
    // color-mix in the later layer has to win.
    expect(colour("var(--accent-tick)")).toBe(
      colour(`color-mix(in oklab, ${overlayAccent}, white 12%)`),
    );
  });

  test("Overlay's --accent and --glass-a levers recompute its tokens", () => {
    load(sheets);
    root.setAttribute("data-theme", "overlay");
    root.setAttribute("data-theme-base", "overlay");
    root.style.setProperty("--accent", "#3a9f4c");
    root.style.setProperty("--glass-a", "0.5");
    expect(colour("var(--accent-tick)")).toBe(
      colour("color-mix(in oklab, #3a9f4c, white 12%)"),
    );
    expect(focusRing(document.body)).toBe(colour("#3a9f4c"));
    expect(colour("var(--surface-glass)")).toBe(colour("rgb(20 20 22 / 0.5)"));
  });

  test("an app's unlayered rule beats the theme", () => {
    load([...sheets, ":root { --accent: #3a9f4c; }"]);
    expect(colour("var(--accent)")).toBe(colour("#3a9f4c"));
  });

  test("touch density wins over every theme", () => {
    load(sheets);
    const touch = "51px";
    expect(declared(overlayCss, "--switch-w")).not.toBe(touch);
    for (const [slug, base] of [
      ["forge", "forge"],
      ["overlay", "overlay"],
      ["ember", "forge"],
    ]) {
      root.setAttribute("data-theme", slug);
      root.setAttribute("data-theme-base", base);
      root.setAttribute("data-density", "touch");
      expect(token(root, "--switch-w"), slug).toBe(touch);
      root.setAttribute("data-density", "desktop");
      expect(token(root, "--switch-w"), slug).not.toBe(touch);
    }
  });

  test("auto density follows the pointer", () => {
    load(sheets);
    const coarse = matchMedia("(pointer: coarse)").matches;
    expect(token(root, "--switch-w")).toBe(
      coarse ? "51px" : declared(forgeCss, "--switch-w"),
    );
  });

  test("a preset beats Forge's :where(:root) and falls back to it", () => {
    load(sheets);
    root.setAttribute("data-theme", "ember");
    root.setAttribute("data-theme-base", "forge");
    expect(colour("var(--accent)")).toBe(colour("oklch(0.7 0.15 30)"));
    expect(token(root, "--switch-w")).toBe("40px");
    expect(token(root, "--text-body")).toBe(declared(forgeCss, "--text-body"));
    expect(focusRing(document.body)).toBe(colour("oklch(0.7 0.15 30)"));
  });

  test("a scoped Overlay root inside Forge themes its subtree", () => {
    load(sheets);
    const scoped = themed(document.body, "overlay", "overlay");
    expect(colour("var(--accent)", scoped)).toBe(colour(overlayAccent));
    expect(focusRing(scoped)).toBe(colour(overlayAccent));
    expect(token(scoped, "--text-body")).toBe(declared(overlayCss, "--text-body"));
    expect(focusRing(document.body)).toBe(colour(forgeAccent));
  });

  test("a scoped Forge root inside Overlay recomputes Forge's derived tokens", () => {
    load(sheets);
    root.setAttribute("data-theme", "overlay");
    root.setAttribute("data-theme-base", "overlay");
    const scoped = themed(document.body, "forge", "forge");
    expect(colour("var(--accent)", scoped)).toBe(colour(forgeAccent));
    expect(focusRing(scoped)).toBe(colour(forgeAccent));
    expect(colour("var(--accent-tick)", scoped)).toBe(
      colour(declared(forgeCss, "--accent-tick")),
    );
  });

  test("touch density reaches scoped theme roots unless they set their own", () => {
    load(sheets);
    root.setAttribute("data-density", "touch");
    const scoped = themed(document.body, "overlay", "overlay");
    expect(token(scoped, "--switch-w")).toBe("51px");
    const desktop = themed(document.body, "overlay", "overlay", { "data-density": "desktop" });
    expect(token(desktop, "--switch-w")).toBe(declared(overlayCss, "--switch-w"));
  });
});
