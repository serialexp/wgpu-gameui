// The gallery in Chromium: a section per manifest component, the theme and
// density switches, stories in their sections, and the coverage page.

import "@aeolun/forge-solid/forge.css";
import { setDensity, setTheme } from "@aeolun/forge-solid";
import { render } from "solid-js/web";
import { afterEach, beforeEach, expect, test } from "vitest";
import { App } from "./App.tsx";
import { manifest } from "./manifest.ts";
import { gallery, setGalleryStories, setRust, showView } from "./state.ts";
import { THEMES } from "./themes.ts";

let container: HTMLDivElement;
let dispose: () => void;
const registered = [...gallery.stories];

beforeEach(() => {
  container = document.createElement("div");
  document.body.append(container);
  dispose = render(() => <App />, container);
});

afterEach(() => {
  dispose();
  container.remove();
  setGalleryStories(registered);
  showView("gallery");
  setTheme("forge");
  setDensity("auto");
});

function choose(name: string, value: string) {
  const select = container.querySelector(`select[name="${name}"]`) as HTMLSelectElement;
  select.value = value;
  select.dispatchEvent(new Event("input", { bubbles: true }));
}

const accent = () => getComputedStyle(document.documentElement).getPropertyValue("--accent").trim();

test("every manifest component has a section in its category", () => {
  const sections = [...container.querySelectorAll("[data-component]")];
  expect(sections.map((section) => section.getAttribute("data-component"))).toEqual(
    manifest.categories.flatMap((category) =>
      manifest.components.filter((component) => component.category === category.id).map((component) => component.id),
    ),
  );
  for (const section of sections) {
    const id = section.getAttribute("data-component") as string;
    expect(section.closest("[data-category]")?.getAttribute("data-category")).toBe(id.split("/")[0]);
  }
  const pending = container.querySelectorAll(".gallery-pending").length;
  const ported = new Set(gallery.stories.flatMap((story) => story.claims)).size;
  expect(pending).toBe(manifest.components.length - ported);
});

test("a story renders in the section of each id it claims", () => {
  setGalleryStories([
    { path: "keys/Probe.story.tsx", claims: ["keys/Key", "keys/Keycap"], Story: () => <b class="probe">probe</b> },
  ]);
  for (const id of ["keys/Key", "keys/Keycap"]) {
    const section = container.querySelector(`[data-component="${id}"]`) as HTMLElement;
    expect(section.querySelector(".probe")?.textContent).toBe("probe");
    expect(section.querySelector(".gallery-pending")).toBeNull();
  }
  const nav = [...container.querySelectorAll(".gallery-nav a")].find((a) => a.getAttribute("href") === "#keys");
  expect(nav?.querySelector("span")?.textContent).toMatch(/^2\//);
});

test("a story that throws shows its error in its own section", () => {
  setGalleryStories([
    {
      path: "keys/Broken.story.tsx",
      claims: ["keys/Key"],
      Story: () => {
        throw new Error("broken story");
      },
    },
  ]);
  const section = container.querySelector('[data-component="keys/Key"]') as HTMLElement;
  expect(section.querySelector(".gallery-error")?.textContent).toContain("broken story");
  expect(container.querySelectorAll("[data-component]").length).toBe(manifest.components.length);
});

test("the theme switch offers Forge, Overlay and the presets, and switches the page", () => {
  expect(THEMES.map((option) => option.slug)).toEqual(["forge", "overlay", "aldermoor-hearth"]);
  const options = [...container.querySelectorAll('select[name="theme"] option')].map((o) => o.getAttribute("value"));
  expect(options).toEqual(["forge", "overlay", "aldermoor-hearth"]);
  const forge = accent();
  choose("theme", "overlay");
  expect(document.documentElement.getAttribute("data-theme")).toBe("overlay");
  expect(document.documentElement.getAttribute("data-theme-base")).toBe("overlay");
  expect(accent()).toBe("#ede6d8");
  choose("theme", "aldermoor-hearth");
  expect(document.documentElement.getAttribute("data-theme-base")).toBe("forge");
  expect(accent()).toBe("#6a954e");
  expect(forge).not.toBe(accent());
});

test("the density switch sets the page's density", () => {
  choose("density", "touch");
  expect(document.documentElement.getAttribute("data-density")).toBe("touch");
  choose("density", "auto");
  expect(document.documentElement.hasAttribute("data-density")).toBe(false);
});

test("the coverage page lists every component, with no report until one is loaded", () => {
  // Its own stories, so the totals don't move as ports land.
  setGalleryStories([{ path: "keys/Keycap.story.tsx", claims: ["keys/Keycap"], Story: () => null }]);
  setRust({ state: "absent", reason: "run `pnpm coverage`" });
  showView("coverage");
  const rows = container.querySelectorAll("tbody tr");
  expect(rows.length).toBe(manifest.components.length);
  expect(container.querySelector(".coverage-run")?.getAttribute("data-run")).toBe("absent");
  expect(container.querySelector('[data-side="wgpu"]')?.textContent).toBe("no report");

  setRust({
    state: "loaded",
    modified: "2026-12-18T10:00:00.000Z",
    report: {
      manifestDigest: manifest.digest,
      gitRev: "abcdef0123",
      themes: ["overlay", "forge"],
      ids: { "keys/Key": { sections: ["keys/Key"], images: ["overlay/keys/Key.png", "forge/keys/Key.png"] } },
    },
  });
  expect(container.querySelector(".coverage-run")?.getAttribute("data-run")).toBe("current");
  const key = container.querySelector('tr[data-id="keys/Key"] [data-side="wgpu"]') as HTMLElement;
  expect([...key.querySelectorAll("a")].map((a) => a.getAttribute("href"))).toEqual([
    "rust/overlay/keys/Key.png",
    "rust/forge/keys/Key.png",
  ]);
  expect(container.querySelector(".coverage-totals")?.textContent).toBe(
    `wgpu 1/${manifest.components.length}, web 1/${manifest.components.length}`,
  );
});
