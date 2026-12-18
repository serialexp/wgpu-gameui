// The package's one CSS entry loads, through its @import chain, the fonts,
// the Phosphor icon fonts, the static tokens and both themes: what a page
// gets from `import "@aeolun/forge-solid/forge.css"`.

import { beforeAll, expect, test } from "vitest";
import forgeEntry from "../../styles/forge.css?url";

beforeAll(async () => {
  const link = document.createElement("link");
  link.rel = "stylesheet";
  link.href = forgeEntry;
  const loaded = new Promise((resolve, reject) => {
    link.onload = resolve;
    link.onerror = reject;
  });
  document.head.append(link);
  await loaded;
});

async function loads(font: string, text: string) {
  const faces = await document.fonts.load(font, text);
  return faces.map((face) => `${face.family.replaceAll('"', "")} ${face.weight} ${face.status}`);
}

test("Plex loads in every weight the DS sets", async () => {
  expect(await loads("400 12px 'IBM Plex Sans'", "Aa")).toEqual(["IBM Plex Sans 100 700 loaded"]);
  expect(await loads("600 12px 'IBM Plex Sans'", "Aa")).toEqual(["IBM Plex Sans 100 700 loaded"]);
  expect(await loads("400 12px 'IBM Plex Mono'", "Aa")).toEqual(["IBM Plex Mono 400 loaded"]);
  expect(await loads("500 12px 'IBM Plex Mono'", "Aa")).toEqual(["IBM Plex Mono 500 loaded"]);
  expect(await loads("600 12px 'IBM Plex Mono'", "Aa")).toEqual(["IBM Plex Mono 600 loaded"]);
});

test("the three Phosphor weights load and draw through their classes", async () => {
  // ph-play is U+E3D0 in each weight's font.
  expect(await loads("16px Phosphor", "\u{e3d0}")).toEqual(["Phosphor normal loaded"]);
  expect(await loads("16px Phosphor-Bold", "\u{e3d0}")).toEqual(["Phosphor-Bold normal loaded"]);
  expect(await loads("16px Phosphor-Fill", "\u{e3d0}")).toEqual(["Phosphor-Fill normal loaded"]);
  for (const [weight, family] of [
    ["ph", "Phosphor"],
    ["ph-bold", "Phosphor-Bold"],
    ["ph-fill", "Phosphor-Fill"],
  ]) {
    const icon = document.createElement("i");
    icon.className = `${weight} ph-play`;
    document.body.append(icon);
    expect(getComputedStyle(icon).fontFamily.replaceAll('"', "")).toBe(family);
    expect(getComputedStyle(icon, "::before").content).toBe('""');
    icon.remove();
  }
});

test("the tokens and both themes arrive through the imports", () => {
  const root = document.documentElement;
  const token = (name: string) => getComputedStyle(root).getPropertyValue(name).trim();
  expect(token("--accent")).not.toBe("");
  expect(token("--motion-spin")).toContain("forge-spin");
  expect(token("--font-mono")).toContain("IBM Plex Mono");
  root.setAttribute("data-theme", "overlay");
  root.setAttribute("data-theme-base", "overlay");
  expect(token("--accent")).toBe("#ede6d8");
  expect(token("--glass-a")).toBe("0.86");
  root.removeAttribute("data-theme");
  root.removeAttribute("data-theme-base");
});
