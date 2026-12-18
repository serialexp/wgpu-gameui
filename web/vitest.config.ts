import { fileURLToPath } from "node:url";
import { playwright } from "@vitest/browser-playwright";
import { searchForWorkspaceRoot } from "vite";
import solid from "vite-plugin-solid";
import { defineConfig } from "vitest/config";

// Tests run as tests whatever the shell says. Under vitest, vite-plugin-solid
// adds the `development` condition, so `solid-js/store` resolves to its dev
// build; a shell's NODE_ENV=production (leviticus has one) would still resolve
// `solid-js` itself to the production build, which has no DEV hooks for the
// store's dev build to register with. Vite reads NODE_ENV after loading this
// file, and the test workers inherit it. (agent-ui/web found this first.)
if (process.env.VITEST) process.env.NODE_ENV = "test";

const PACKAGE_TESTS = "packages/*/src/**/*.test.{ts,tsx}";
const BROWSER_TESTS = [
  "tests/**/*.browser.test.ts",
  "packages/*/src/**/*.browser.test.{ts,tsx}",
  "gallery/src/**/*.browser.test.{ts,tsx}",
];
// The gallery imports the shared manifest from outside web/ (as its own
// vite.config.ts allows).
const MANIFEST = fileURLToPath(new URL("../forge/manifest.json", import.meta.url));

export default defineConfig({
  test: {
    projects: [
      {
        test: {
          name: "node",
          include: ["scripts/**/*.test.ts"],
          environment: "node",
        },
      },
      {
        // Component logic and ARIA in jsdom: fast, no layout.
        plugins: [solid()],
        test: {
          name: "dom",
          include: [PACKAGE_TESTS],
          exclude: ["**/*.browser.test.*", "**/node_modules/**"],
          environment: "jsdom",
          setupFiles: ["@testing-library/jest-dom/vitest"],
        },
      },
      {
        // Clean consumers of the package, installed, built and rendered in
        // Chromium through Playwright. See fixtures/README.md.
        test: {
          name: "consumers",
          include: ["fixtures/*.test.ts"],
          environment: "node",
          testTimeout: 300_000,
          hookTimeout: 300_000,
        },
      },
      {
        // Real Chromium: the cascade, computed styles and layout can't be faked
        // in jsdom. See docs/design/forge-web.md, "Cascade".
        plugins: [solid()],
        server: { fs: { allow: [searchForWorkspaceRoot(process.cwd()), MANIFEST] } },
        test: {
          name: "browser",
          include: BROWSER_TESTS,
          browser: {
            enabled: true,
            headless: true,
            provider: playwright(),
            instances: [{ browser: "chromium" }],
          },
        },
      },
    ],
  },
});
