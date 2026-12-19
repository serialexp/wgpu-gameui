// What every benchmark here shares: the Forge stylesheet, mounting, and the measurement itself.
// See bench/README.md for what the numbers mean and how to record and compare them.

import { DEV, type JSX } from "solid-js";
import { render } from "solid-js/web";
import type { Bench } from "vitest";
import { commands } from "vitest/browser";
import { setTheme } from "../packages/forge-solid/src/index.ts";
import forgeEntry from "../packages/forge-solid/styles/forge.css?url";

/** Load forge.css, select the Forge theme, and refuse to measure Solid's development build. */
export async function loadForge() {
  // The perf project resolves solid-js without the `development` condition; if that ever
  // changes, every number here would measure DEV bookkeeping a production bundle doesn't do.
  if (DEV) throw new Error("benchmarks must run on the production build of solid-js (DEV is set)");
  if (!document.querySelector("link[data-bench-forge]")) {
    const link = document.createElement("link");
    link.rel = "stylesheet";
    link.href = forgeEntry;
    link.setAttribute("data-bench-forge", "");
    const loaded = new Promise((resolve, reject) => {
      link.onload = resolve;
      link.onerror = reject;
    });
    document.head.append(link);
    await loaded;
    await document.fonts.ready;
  }
  setTheme("forge");
  document.body.style.margin = "0";
}

export interface Mounted {
  el: HTMLElement;
  dispose: () => void;
}

/** Render `ui` into a fresh element on the page. */
export function mount(ui: () => JSX.Element): Mounted {
  const el = document.createElement("div");
  document.body.append(el);
  const dispose = render(ui, el);
  return {
    el,
    dispose: () => {
      dispose();
      el.remove();
    },
  };
}

const microtask = () => new Promise<void>((r) => queueMicrotask(r));

/**
 * Resolve once the frame now being prepared has gone through its ResizeObserver step and
 * painted: a message posted from the ResizeObserver callback runs as the first task after the
 * frame's rendering update (rAF callbacks, style, layout, observers, paint, commit). Resolves
 * with the time that message ran.
 */
function afterFrameRendered(): Promise<number> {
  return new Promise((resolve) => {
    requestAnimationFrame(() => {
      const marker = document.createElement("div");
      marker.style.cssText = "position:fixed;left:0;top:0;width:1px;height:1px;pointer-events:none";
      document.body.append(marker);
      const ro = new ResizeObserver(() => {
        ro.disconnect();
        marker.remove();
        const ch = new MessageChannel();
        ch.port1.onmessage = () => resolve(performance.now());
        ch.port2.postMessage(null);
      });
      ro.observe(marker);
    });
  });
}

/**
 * The main thread's time for `action` and the frame it causes, in ms, without the wait for
 * the frame in between: the action itself and its microtasks, the style and layout of what it
 * changed, then the next frame from its first animation-frame callback until it has painted
 * (the components' own rAF callbacks, style, layout, ResizeObserver callbacks, paint). Raster
 * and compositing on other threads are not counted.
 */
export async function frameCost(action: () => void): Promise<number> {
  let frameStart = 0;
  // Queued before the action, so it runs ahead of any callback the action queues.
  const started = new Promise<void>((r) =>
    requestAnimationFrame(() => {
      frameStart = performance.now();
      r();
    }),
  );
  const t0 = performance.now();
  action();
  await microtask();
  await microtask();
  void document.body.offsetHeight;
  const t1 = performance.now();
  const rendered = afterFrameRendered();
  await started;
  const end = await rendered;
  return t1 - t0 + (end - frameStart);
}

/**
 * The main thread's time for one frame while something animates on its own (a held drag
 * auto-scrolling): from the frame's start time to the end of its rendering update.
 */
export async function heldFrameCost(): Promise<number> {
  // Queue from inside a frame, so in the next one this runs after the callbacks the animation
  // queued during the current frame.
  await new Promise((r) => requestAnimationFrame(r));
  let frameStart = 0;
  const started = new Promise<void>((r) =>
    requestAnimationFrame((ts) => {
      frameStart = ts;
      r();
    }),
  );
  const rendered = afterFrameRendered();
  await started;
  return (await rendered) - frameStart;
}

/** Two rendered frames: what a mount, a scroll or a measurement settles in. */
export async function settle() {
  await afterFrameRendered();
  await afterFrameRendered();
}

export interface CaseOptions {
  /** Measured samples (default 20). Two warm-up runs come first. */
  iterations?: number;
  /** Before each sample (warm-up included), outside the measurement. */
  beforeEach?: () => void | Promise<void>;
  /** After each sample, outside the measurement. */
  afterEach?: () => void | Promise<void>;
}

/**
 * Run one benchmark named `name` and write its result to bench/.latest/<name>.json, which
 * `pnpm bench:compare` and `pnpm bench:record` read. A name ends in what it measures:
 * `.frame` (frameCost of `action`) or `.held` (heldFrameCost; `action` is ignored).
 */
export async function measure(bench: Bench, name: string, action: () => void, opts: CaseOptions = {}) {
  const held = name.endsWith(".held");
  if (!held && !name.endsWith(".frame")) throw new Error(`${name}: a bench name ends in .frame or .held`);
  const profile = __BENCH_PROFILE__ !== "" && new RegExp(__BENCH_PROFILE__).test(name);
  if (profile) await commands.profileStart();
  const result = await bench(
    name,
    { writeResult: `bench/.latest/${name}.json`, beforeEach: opts.beforeEach, afterEach: opts.afterEach },
    async () => ({ overriddenDuration: held ? await heldFrameCost() : await frameCost(action) }),
  ).run({ iterations: opts.iterations ?? 20, time: 0, warmupIterations: 2, warmupTime: 0 });
  // The whole run, warm-up and setup included: what to look at, not a second measurement.
  if (profile) console.log(`${name} (bench/.latest/${name}.cpuprofile)\n${await commands.profileStop(`bench/.latest/${name}.cpuprofile`)}`);
  return result;
}

export const mouse = (target: EventTarget, type: string, x: number, y: number, extra: MouseEventInit = {}) =>
  target.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, button: 0, clientX: x, clientY: y, ...extra }));

/** Set an input's value and fire `input`, as typing would. */
export function typeInto(input: HTMLInputElement | HTMLTextAreaElement, value: string) {
  input.value = value;
  input.dispatchEvent(new InputEvent("input", { bubbles: true }));
}

/** The nearest ancestor of `el` (or `el`) that scrolls vertically. */
export function scrollerOf(el: Element): HTMLElement {
  let s: HTMLElement | null = el as HTMLElement;
  while (s && !["auto", "scroll"].includes(getComputedStyle(s).overflowY)) s = s.parentElement;
  if (!s) throw new Error("no scroller");
  return s;
}

/** Scroll `el` to `top` and run its scroll handlers now, as the tests do. */
export function scrollTo(el: HTMLElement, top: number, left?: number) {
  el.scrollTop = top;
  if (left !== undefined) el.scrollLeft = left;
  el.dispatchEvent(new Event("scroll"));
}
