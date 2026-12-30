// Photograph gallery stories, one PNG per component and theme, to look at a port without a window:
//
//   pnpm shot timeline/Timeline palette/HotkeySheet
//
// Starts the gallery itself. Writes test_output/web_gallery/<theme>/<category>/<Component>.png
// at the repo root (gitignored) and prints the paths.

import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { chromium } from "playwright";
import { createServer } from "vite";
import { SHOTS_DIR, WEB_DIR } from "./paths.ts";

const ids = process.argv.slice(2);
if (!ids.length) {
  console.error("usage: pnpm shot <category/Component> …");
  process.exit(2);
}

const server = await createServer({ root: join(WEB_DIR, "gallery"), logLevel: "error", server: { port: 0 } });
await server.listen();
const url = server.resolvedUrls?.local[0];
if (!url) throw new Error("the gallery has no local URL");
const browser = await chromium.launch();
try {
  const page = await browser.newPage({ viewport: { width: 1400, height: 1000 }, deviceScaleFactor: 2 });
  page.on("pageerror", (e) => console.error(`page error: ${e.message}`));
  await page.goto(url);
  for (const theme of ["forge", "overlay"]) {
    await page.getByLabel("Theme").selectOption({ label: theme === "forge" ? "Forge" : "Overlay" });
    for (const id of ids) {
      const section = page.locator(`[data-component="${id}"]`);
      await section.scrollIntoViewIfNeeded();
      // Canvases and virtual rows settle over a few frames once in view.
      await page.waitForTimeout(300);
      const out = join(SHOTS_DIR, theme, `${id}.png`);
      mkdirSync(dirname(out), { recursive: true });
      await section.screenshot({ path: out });
      console.log(out);
    }
  }
} finally {
  await browser.close();
  await server.close();
}
