// Timeline in Chromium: a rig of thousands of tracks mounts the rows in view and draws the keys in
// view and a margin on one canvas, a small scroll draws nothing, and below 1 px per frame a row draws
// at most a key per pixel. Work is asserted as counts, never as durations (docs/design/forge-web.md,
// "Performance"). And what is drawn sits where a press finds it.
import { render } from "@solidjs/testing-library";
import { createSignal, type JSX } from "solid-js";
import { afterEach, beforeAll, describe, expect, test, vi } from "vitest";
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

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
  vi.restoreAllMocks();
});

function mount(ui: () => JSX.Element) {
  const result = render(ui);
  cleanup = result.unmount;
  return result;
}

const nextFrame = () => new Promise((r) => requestAnimationFrame(() => r(null)));

/** The lanes' canvas. */
const lanesOf = (r: { container: HTMLElement }) => r.container.querySelector("[data-tl-lanes]") as HTMLCanvasElement;
/** Counts what is stamped from now on: a key, or a strip of evenly spaced ones, is one `drawImage`. */
const countStamps = () => vi.spyOn(CanvasRenderingContext2D.prototype, "drawImage");
/** The colour drawn on the lanes at (x, y) of the page, as [r, g, b, a]. */
function drawnAt(canvas: HTMLCanvasElement, x: number, y: number): number[] {
  const r = canvas.getBoundingClientRect();
  const dpr = canvas.width / r.width;
  const ctx = canvas.getContext("2d") as CanvasRenderingContext2D;
  return [...ctx.getImageData(Math.floor((x - r.left) * dpr), Math.floor((y - r.top) * dpr), 1, 1).data];
}
/** The page position of frame `t` in the lane of track `id`, at `ppf` px a frame. */
function cell(r: { container: HTMLElement }, id: string, t: number, ppf = 6) {
  const lane = r.container.querySelector(`[data-track="${id}"] [data-tl-lane]`) as HTMLElement;
  const b = lane.getBoundingClientRect();
  return { lane, x: b.left + 10 + (t + 0.5) * ppf, y: b.top + b.height / 2 };
}

function mouse(target: EventTarget, type: string, x: number, y: number, extra: MouseEventInit = {}) {
  target.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, button: 0, ...extra }));
}
import { OVERSCAN } from "../foundation/virtual.ts";
import { timelineRig as rig } from "../scale.test-util.ts";
import { createLanePainter, type LaneRow, STRIP } from "./lanes.ts";
import { makeRow, type TimelineKey } from "./model.ts";
import { Timeline, type TimelineTrack } from "./Timeline.tsx";

const HEIGHT = 320;
const WIDTH = 900;
const HEADER = 176;
/** Rows the scroller (HEIGHT − transport − ruler) plus overscan can show, one partial each end. */
const ROWS = Math.ceil((HEIGHT + 2 * OVERSCAN) / 20) + 2;
/** px the canvas can span past the view on both sides together: a margin and what rounding out adds. */
const MARGIN = 4 * OVERSCAN;
/** Rows the canvas can hold. */
const DRAWN_ROWS = Math.ceil((HEIGHT + MARGIN) / 20) + 1;
/** Keys a row can draw, one every `step` frames: the canvas and a glyph's reach each side. */
const drawnKeys = (ppf: number, step: number) => Math.ceil((WIDTH - HEADER + MARGIN + 28) / ppf / step) + 1;

describe("Timeline at scale", () => {
  test("2 200 tracks × 1 200 keys mount the rows in view and draw the keys in view, and scrolling swaps them", async () => {
    const tracks = rig(200, 2400, 2);
    const stamps = countStamps();
    const r = mount(() => (
      <div style={{ width: `${WIDTH}px` }}>
        <Timeline tracks={tracks} length={2400} height={HEIGHT} />
      </div>
    ));
    const rows = () => r.container.querySelectorAll("[data-vrow]").length;
    // 1 201 keys a row; those drawn go in strips, with single ones where a strip is cut off.
    const most = DRAWN_ROWS * (Math.ceil(drawnKeys(6, 2) / STRIP) + 2 * STRIP);
    await expect.poll(rows).toBeLessThanOrEqual(ROWS);
    expect(rows()).toBeGreaterThan(5);
    await expect.poll(() => stamps.mock.calls.length).toBeGreaterThan(100);
    await nextFrame();
    const box = r.getByRole("application");
    stamps.mockClear();
    box.scrollTop = 20 * 1500;
    box.scrollLeft = 6 * 1200;
    await expect.poll(() => r.container.querySelector('[data-track="b0"]')).toBeNull();
    expect(r.container.querySelector('[data-track="b136.3"]')).toBeTruthy();
    expect(rows()).toBeLessThanOrEqual(ROWS);
    await nextFrame();
    await nextFrame();
    // The scroll's own event, and at most one more for rows that measured late.
    expect(stamps.mock.calls.length).toBeGreaterThan(100);
    expect(stamps.mock.calls.length).toBeLessThanOrEqual(2 * most);
    const at = cell(r, "b136.6", 1220);
    expect(drawnAt(lanesOf(r), at.x, at.y)[3]).toBe(255);
    const between = cell(r, "b136.6", 1221);
    expect(drawnAt(lanesOf(r), between.x, between.y - 3)[3]).toBe(0);
    // The canvas stays the size of the view and its margin, however long the rig is.
    const c = lanesOf(r).getBoundingClientRect();
    expect(c.width).toBeLessThanOrEqual(WIDTH - HEADER + MARGIN);
    expect(c.height).toBeLessThanOrEqual(HEIGHT + MARGIN);
  });

  test("scrolling inside the canvas's margin draws no key again", async () => {
    const tracks = rig(200, 2400, 2);
    const r = mount(() => (
      <div style={{ width: `${WIDTH}px` }}>
        <Timeline tracks={tracks} length={2400} height={HEIGHT} />
      </div>
    ));
    const box = r.getByRole("application");
    box.scrollTop = OVERSCAN * 20 + 10;
    box.scrollLeft = OVERSCAN * 10 + 10;
    for (let i = 0; i < 4; i++) await nextFrame();
    const stamps = countStamps();
    box.scrollTop += 4;
    box.scrollLeft += 4;
    for (let i = 0; i < 3; i++) await nextFrame();
    expect(stamps).not.toHaveBeenCalled();
    box.scrollTop += 2 * OVERSCAN;
    await expect.poll(() => stamps.mock.calls.length).toBeGreaterThan(0);
  });

  test("mounting a rig reads the keys of the rows in view, not every key of every track", async () => {
    // Count every element read of every key array: building all 200 group summaries and checking
    // all 2 000 channels are sorted read each of the 2.4 M keys at least once.
    let reads = 0;
    const counted = (keys: TimelineTrack["keys"]) =>
      keys &&
      new Proxy(keys, {
        get(target, p, recv) {
          if (typeof p === "string" && p.charCodeAt(0) <= 57) reads++;
          return Reflect.get(target, p, recv);
        },
      });
    const stamps = countStamps();
    const tracks = rig(200, 2400, 2).map((t) => (t.keys ? { ...t, keys: counted(t.keys) } : t));
    const r = mount(() => (
      <div style={{ width: `${WIDTH}px` }}>
        <Timeline tracks={tracks} length={2400} height={HEIGHT} />
      </div>
    ));
    await expect.poll(() => stamps.mock.calls.length).toBeGreaterThan(100);
    await nextFrame();
    // Drawn: at most DRAWN_ROWS rows, each channel's sorted check reading its 1 201 keys twice, the
    // groups those rows meet (a group is 11 rows) whose summaries read their ten channels once,
    // and each row's binary searches and the keys it draws, hold bars and all. All of it, as
    // before, is over 4.8 M.
    const groups = Math.ceil(DRAWN_ROWS / 11) + 1;
    const perRow = 4 * drawnKeys(6, 2) + 100;
    expect(reads).toBeLessThan(DRAWN_ROWS * 2 * 1201 + groups * 10 * 1201 + 2 * DRAWN_ROWS * perRow);
  });

  test("below 1 px per frame a row draws at most one key per pixel", async () => {
    // One track with a key on every frame, so every stamp is that row's.
    const tracks = rig(1, 2400, 1).slice(1, 2);
    const stamps = countStamps();
    const r = mount(() => (
      <div style={{ width: `${WIDTH}px` }}>
        <Timeline tracks={tracks} length={2400} height={HEIGHT} zoom={0.5} />
      </div>
    ));
    await expect.poll(() => stamps.mock.calls.length).toBeGreaterThan(20);
    for (let i = 0; i < 3; i++) await nextFrame();
    stamps.mockClear();
    // Any change of the picture draws it once more: take a key that is alone in it.
    const at = cell(r, "b0.0", 100, 0.5);
    mouse(at.lane, "mousedown", at.x, at.y);
    mouse(window, "mouseup", at.x, at.y);
    await expect.poll(() => stamps.mock.calls.length).toBeGreaterThan(20);
    await nextFrame();
    // 2 401 keys fall on 1 201 pixels: strips of those, single ones at the ends and around the
    // selected key, which is drawn over the others.
    expect(stamps.mock.calls.length).toBeLessThanOrEqual(1201 / STRIP + 4 * STRIP);
  });

  test("a marquee selects the keys under it", async () => {
    const tracks: TimelineTrack[] = [
      { id: "a", label: "A", keys: [{ t: 2 }, { t: 4 }, { t: 30 }] },
      { id: "b", label: "B", keys: [{ t: 3 }, { t: 40 }] },
    ];
    const r = mount(() => (
      <div style={{ width: `${WIDTH}px` }}>
        <Timeline tracks={tracks} length={60} height={HEIGHT} />
      </div>
    ));
    await nextFrame();
    const lane = r.container.querySelector('[data-track="a"]')?.children[1] as HTMLElement;
    const lb = lane.getBoundingClientRect();
    // From before frame 2 on row A to past frame 4 on row B (6 px per frame, 10 px pad).
    mouse(lane, "mousedown", lb.left + 5, lb.top + 2);
    mouse(window, "mousemove", lb.left + 10 + 5 * 6, lb.top + 35);
    expect(r.container.querySelector("[data-tl-marquee]")).toBeTruthy();
    mouse(window, "mouseup", lb.left + 10 + 5 * 6, lb.top + 35);
    expect(r.getByText("3 keys")).toBeTruthy();
  });
});

describe("strips of evenly spaced keys", () => {
  const paint = (rows: LaneRow[], ppf: number) => {
    const canvas = document.createElement("canvas");
    canvas.width = 1600;
    canvas.height = 40;
    const ctx = canvas.getContext("2d", { willReadFrequently: true }) as CanvasRenderingContext2D;
    const painter = createLanePainter({ key: "#ccd3db", quiet: "#6b7280", selected: "#5ed5dd", selectedEdge: "#0a3a3d", glow: "rgba(60,200,210,0.5)" });
    const stamps = countStamps();
    painter.paint(ctx, { x0: 300, y0: 0, x1: 1100, y1: 20, ppf, dpr: 2, drag: 0 }, rows);
    const n = stamps.mock.calls.length;
    stamps.mockRestore();
    return { n, data: ctx.getImageData(0, 0, 1600, 40).data };
  };
  const row = (keys: TimelineKey[], muted: boolean): LaneRow => {
    const tr: TimelineTrack = { id: "a", label: "A", keys, muted };
    return { row: makeRow(tr, 0, keys, null, false), index: 0, sets: [], locked: false };
  };

  test.each([
    { ppf: 1, step: 1, muted: false },
    { ppf: 1, step: 1, muted: true },
    { ppf: 3, step: 2, muted: false },
    { ppf: 0.5, step: 2, muted: true },
  ])("draw what the keys draw one by one: $ppf px a frame, a key every $step, muted $muted", ({ ppf, step, muted }) => {
    const keys = Array.from({ length: 2000 }, (_, i) => ({ t: i * step }));
    const run = paint([row(keys, muted)], ppf);
    // One row per key can't form a run. The first row draws the line; its two keys are out of view.
    const single = paint([row([{ t: 0 }, { t: 1999 * step }], muted), ...keys.map((k) => row([k], muted))], ppf);
    expect(run.n).toBeLessThan(single.n / 1.5);
    // Blending rounds, so a strip may be a step or two off in a channel.
    let worst = 0;
    for (let i = 0; i < run.data.length; i++) worst = Math.max(worst, Math.abs(run.data[i] - single.data[i]));
    expect(worst).toBeLessThanOrEqual(6);
  });
});

describe("what the lanes show", () => {
  const setup = () => {
    const [tracks, setTracks] = createSignal<TimelineTrack[]>([
      { id: "a", label: "A", keys: [{ t: 5, interp: "hold" }, { t: 15 }, { t: 30 }] },
      { id: "b", label: "B", keys: [{ t: 5 }] },
    ]);
    const r = mount(() => (
      <div style={{ width: `${WIDTH}px` }}>
        <Timeline tracks={tracks()} length={60} height={HEIGHT} onChange={setTracks} />
      </div>
    ));
    return { r, tracks };
  };
  const at = (r: { container: HTMLElement }, id: string, t: number) => {
    const c = cell(r, id, t);
    return drawnAt(lanesOf(r), c.x, c.y);
  };

  test("a key is drawn where a press grabs it, and moves with the drag before it is dropped", async () => {
    const { r, tracks } = setup();
    await expect.poll(() => at(r, "a", 15)[3]).toBe(255);
    const idle = at(r, "a", 15);
    const p = cell(r, "a", 15);
    mouse(p.lane, "mousedown", p.x, p.y);
    await expect.poll(() => at(r, "a", 15)).not.toEqual(idle);
    const selected = at(r, "a", 15);
    mouse(window, "mousemove", p.x + 6 * 5, p.y);
    await expect.poll(() => at(r, "a", 20)).toEqual(selected);
    expect(tracks()[0].keys?.map((k) => k.t)).toEqual([5, 15, 30]);
    mouse(window, "mouseup", p.x + 6 * 5, p.y);
    expect(tracks()[0].keys?.map((k) => k.t)).toEqual([5, 20, 30]);
    await nextFrame();
    await nextFrame();
    expect(at(r, "a", 20)).toEqual(selected);
  });

  test("a hold key's bar runs to the next key, thicker than the line that joins the others", async () => {
    const { r } = setup();
    await expect.poll(() => at(r, "a", 15)[3]).toBe(255);
    const off = (t: number, dy: number) => {
      const c = cell(r, "a", t);
      return drawnAt(lanesOf(r), c.x, c.y + dy)[3];
    };
    expect(off(10, -1)).toBeGreaterThan(0);
    expect(off(22, -1) === 0 || off(22, 1) === 0).toBe(true);
    expect(off(22, 0) + off(22, -1)).toBeGreaterThan(0);
    expect(off(45, 0)).toBe(0);
  });

  test("a new accent redraws the selected keys in it", async () => {
    const { r } = setup();
    await expect.poll(() => at(r, "b", 5)[3]).toBe(255);
    const p = cell(r, "b", 5);
    const idle = at(r, "b", 5);
    mouse(p.lane, "mousedown", p.x, p.y);
    mouse(window, "mouseup", p.x, p.y);
    await expect.poll(() => at(r, "b", 5)).not.toEqual(idle);
    try {
      document.documentElement.style.setProperty("--accent-tick", "rgb(1, 200, 3)");
      await expect.poll(() => at(r, "b", 5)).toEqual([1, 200, 3, 255]);
    } finally {
      document.documentElement.style.removeProperty("--accent-tick");
    }
  });
});
