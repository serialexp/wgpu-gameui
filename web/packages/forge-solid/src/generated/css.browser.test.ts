// The CSS-as-strings module, injected as one <style> the way a text-CSS
// consumer (Studio's esbuild setup) would: no @import is left to resolve, and
// the asset URLs land under the base the consumer passes.

import { beforeAll, expect, test } from "vitest";
import plexSans from "../../assets/fonts/plex-sans.woff2?url";
import { forgeCss } from "./css.ts";

// Where the dev server serves the package's assets/ directory, as a consumer
// would know it: one asset's served URL, less its path under assets/.
const assetBase = new URL(plexSans.slice(0, -"fonts/plex-sans.woff2".length), location.href).href;

beforeAll(() => {
  const style = document.createElement("style");
  style.textContent = forgeCss(assetBase);
  document.head.append(style);
});

test("nothing is left to import, and every asset URL is under the base", () => {
  const css = forgeCss(assetBase);
  expect(css).not.toContain("@import");
  const urls = [...css.matchAll(/url\("([^"]*)"\)/g)].map((match) => match[1]);
  const assets = urls.filter((url) => !url.startsWith("data:"));
  expect(assets.length).toBeGreaterThan(0);
  for (const url of assets) expect(url.startsWith(assetBase)).toBe(true);
});

test("the fonts load from the base", async () => {
  const faces = async (font: string, text: string) =>
    (await document.fonts.load(font, text)).map((face) => face.status);
  expect(await faces("600 12px 'IBM Plex Mono'", "Aa")).toEqual(["loaded"]);
  expect(await faces("400 12px 'IBM Plex Sans'", "Aa")).toEqual(["loaded"]);
  // ph-play, U+E3D0.
  expect(await faces("16px Phosphor-Fill", "\u{e3d0}")).toEqual(["loaded"]);
});

test("the tokens and both themes arrive", () => {
  const root = document.documentElement;
  const token = (name: string) => getComputedStyle(root).getPropertyValue(name).trim();
  expect(token("--motion-spin")).toContain("forge-spin");
  root.setAttribute("data-theme", "overlay");
  root.setAttribute("data-theme-base", "overlay");
  expect(token("--accent")).toBe("#ede6d8");
  root.removeAttribute("data-theme");
  root.removeAttribute("data-theme-base");
});
