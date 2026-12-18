// Consumer smoke fixtures: each fixture is a clean consumer of the package,
// linked the way agent-ui/web and Studio link it, under that consumer's
// bundler config. Each is installed from scratch, built, served and rendered
// in Chromium, and must show Forge's fonts, icons, cursors and themes with a
// single solid-js. See fixtures/README.md and docs/design/forge-web.md.

import { type ChildProcess, spawn } from "node:child_process";
import { readFile, rm } from "node:fs/promises";
import { createServer, type Server } from "node:http";
import { type AddressInfo, createServer as createNetServer } from "node:net";
import { extname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { type Browser, chromium, type Page } from "playwright";
import { afterAll, beforeAll, describe, expect, test } from "vitest";

const FIXTURES = fileURLToPath(new URL(".", import.meta.url));

/** The environment of a clean shell: none of vitest's own variables. */
function cleanEnv(): NodeJS.ProcessEnv {
  const env = { ...process.env };
  for (const key of Object.keys(env)) if (key === "NODE_ENV" || key.startsWith("VITEST")) delete env[key];
  return env;
}

/** pnpm, as the running `pnpm test` was started, else from PATH. */
function pnpm(args: string[]): [string, string[]] {
  const execpath = process.env.npm_execpath;
  if (execpath && /\.[cm]?js$/.test(execpath)) return [process.execPath, [execpath, ...args]];
  return [execpath || "pnpm", args];
}

function run(cwd: string, command: string, args: string[]): Promise<void> {
  return new Promise((done, fail) => {
    const child = spawn(command, args, { cwd, env: cleanEnv(), stdio: ["ignore", "pipe", "pipe"] });
    let output = "";
    child.stdout.on("data", (chunk) => (output += chunk));
    child.stderr.on("data", (chunk) => (output += chunk));
    child.on("error", fail);
    child.on("close", (code) => {
      if (code === 0) done();
      else fail(new Error(`${command} ${args.join(" ")} in ${cwd} exited ${code}:\n${output}`));
    });
  });
}

/** Wipe the fixture's install and build, then install from its lockfile and build. */
async function installAndBuild(dir: string) {
  await rm(join(dir, "node_modules"), { recursive: true, force: true });
  await rm(join(dir, "dist"), { recursive: true, force: true });
  await run(dir, ...pnpm(["install", "--frozen-lockfile", "--prefer-offline"]));
  await run(dir, ...pnpm(["run", "build"]));
}

const TYPES: Record<string, string> = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".css": "text/css",
  ".json": "application/json",
  ".woff2": "font/woff2",
  ".txt": "text/plain",
};

/** A static server for `dir`. */
async function serve(dir: string): Promise<{ url: string; server: Server }> {
  const root = resolve(dir) + sep;
  const server = createServer(async (request, response) => {
    const path = decodeURIComponent(new URL(request.url ?? "/", "http://host").pathname);
    const file = resolve(root, `.${path === "/" ? "/index.html" : path}`);
    try {
      if (!file.startsWith(root)) throw new Error("outside the root");
      const body = await readFile(file);
      response.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream" });
      response.end(body);
    } catch {
      response.writeHead(404).end();
    }
  });
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
  return { url: `http://127.0.0.1:${(server.address() as AddressInfo).port}/`, server };
}

async function freePort(): Promise<number> {
  const server = createNetServer();
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
  const { port } = server.address() as AddressInfo;
  await new Promise((done) => server.close(done));
  return port;
}

/** Wait until `url` answers, for a dev server that is starting. */
async function reachable(url: string, child: ChildProcess) {
  for (let attempt = 0; attempt < 600; attempt++) {
    if (child.exitCode !== null) throw new Error(`the dev server exited ${child.exitCode}`);
    try {
      if ((await fetch(url)).ok) return;
    } catch {
      // not listening yet
    }
    await new Promise((done) => setTimeout(done, 100));
  }
  throw new Error(`${url} never answered`);
}

let browser: Browser;
beforeAll(async () => {
  browser = await chromium.launch();
});
afterAll(async () => {
  await browser?.close();
});

interface Problems {
  console: string[];
  requests: string[];
}

async function open(url: string): Promise<{ page: Page; problems: Problems }> {
  const page = await browser.newPage();
  const problems: Problems = { console: [], requests: [] };
  page.on("console", (message) => {
    if (message.type() === "error" || message.type() === "warning") problems.console.push(message.text());
  });
  page.on("pageerror", (error) => problems.console.push(String(error)));
  page.on("requestfailed", (request) => problems.requests.push(`${request.url()} failed`));
  page.on("response", (response) => {
    if (response.status() >= 400) problems.requests.push(`${response.url()} ${response.status()}`);
  });
  await page.goto(url);
  await page.waitForSelector("#popup", { state: "attached" });
  return { page, problems };
}

/** What the page shows, read in the page. */
function inspect(page: Page) {
  return page.evaluate(async () => {
    const element = (id: string) => document.getElementById(id) as HTMLElement;
    const statuses = async (font: string, text: string) =>
      (await document.fonts.load(font, text)).map((face) => face.status);
    const token = (name: string) => getComputedStyle(element("root")).getPropertyValue(name).trim();
    const root = element("root");
    const seen = {
      // Solid's Portal mounts its own container in the mount element.
      popupInRoot: element("popup").parentElement?.parentElement === root,
      plexMono600: await statuses("600 12px 'IBM Plex Mono'", "Aa"),
      plexSans: await statuses("400 12px 'IBM Plex Sans'", "Aa"),
      phosphorFill: await statuses("16px Phosphor-Fill", "\u{e3d0}"),
      iconFamily: getComputedStyle(element("icon")).fontFamily.replaceAll('"', ""),
      cursor: getComputedStyle(element("cursor")).cursor,
      forgeAccent: token("--accent"),
      overlay: { theme: "", base: "", accent: "" },
    };
    // An app signal into a package component: Solid updates it synchronously.
    (window as unknown as { forgeFixture: { setSlug(slug: string): void } }).forgeFixture.setSlug("overlay");
    seen.overlay = {
      theme: root.getAttribute("data-theme") ?? "",
      base: root.getAttribute("data-theme-base") ?? "",
      accent: token("--accent"),
    };
    return seen;
  });
}

async function expectForgePage(url: string) {
  const { page, problems } = await open(url);
  try {
    const seen = await inspect(page);
    // Context crosses from the package's ThemeRoot to its ForgePortal, and
    // the app's signal drives the package's component: one solid-js.
    expect(seen.popupInRoot).toBe(true);
    expect(seen.overlay).toEqual({ theme: "overlay", base: "overlay", accent: "#ede6d8" });
    expect(seen.plexMono600).toEqual(["loaded"]);
    expect(seen.plexSans).toEqual(["loaded"]);
    expect(seen.phosphorFill).toEqual(["loaded"]);
    expect(seen.iconFamily).toBe("Phosphor-Fill");
    expect(seen.cursor).toMatch(/^url\("data:image\/svg\+xml,/);
    expect(seen.forgeAccent).not.toBe("");
    expect(seen.forgeAccent).not.toBe("#ede6d8");
    expect(problems).toEqual({ console: [], requests: [] });
  } finally {
    await page.close();
  }
}

/** The distinct solid-js package directories among a bundle's module paths. */
function solidCopies(paths: string[]): string[] {
  const dirs = paths.flatMap((path) => {
    const match = /^(.*\/node_modules\/solid-js)\//.exec(resolve(path));
    return match ? [match[1]] : [];
  });
  return [...new Set(dirs)];
}

describe("agent-ui's Vite config", () => {
  const dir = join(FIXTURES, "consumer-vite");

  beforeAll(() => installAndBuild(dir));

  test("the build holds one solid-js", async () => {
    const modules: string[] = JSON.parse(await readFile(join(dir, "dist/modules.json"), "utf8"));
    expect(solidCopies(modules)).toEqual([join(dir, "node_modules/.pnpm/solid-js@1.9.21/node_modules/solid-js")]);
  });

  test("the build renders Forge", async () => {
    const { url, server } = await serve(join(dir, "dist"));
    try {
      await expectForgePage(url);
    } finally {
      server.close();
    }
  });

  test("the dev server renders Forge", async () => {
    const port = await freePort();
    const vite = spawn(
      process.execPath,
      [join(dir, "node_modules/vite/bin/vite.js"), "--port", String(port), "--strictPort", "--host", "127.0.0.1"],
      { cwd: dir, env: cleanEnv(), stdio: "ignore" },
    );
    try {
      const url = `http://127.0.0.1:${port}/`;
      await reachable(url, vite);
      await expectForgePage(url);
    } finally {
      vite.kill();
    }
  });
});

describe("Studio's esbuild config", () => {
  const dir = join(FIXTURES, "consumer-esbuild");

  beforeAll(() => installAndBuild(dir));

  test("the bundle holds one solid-js", async () => {
    const meta: { inputs: Record<string, unknown> } = JSON.parse(await readFile(join(dir, "dist/meta.json"), "utf8"));
    const inputs = Object.keys(meta.inputs).map((input) => join(dir, input));
    expect(solidCopies(inputs)).toEqual([join(dir, "node_modules/.pnpm/solid-js@1.9.21/node_modules/solid-js")]);
  });

  test("the bundle renders Forge", async () => {
    const { url, server } = await serve(join(dir, "dist"));
    try {
      await expectForgePage(url);
    } finally {
      server.close();
    }
  });
});
