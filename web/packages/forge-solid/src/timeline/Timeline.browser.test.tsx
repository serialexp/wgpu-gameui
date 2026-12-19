// Timeline in Chromium: a rig of thousands of tracks mounts the rows and keys in view (rows by the
// vertical window, keys by the frames in view), and below 1 px per frame a row mounts at most a key
// per pixel. Every assertion is a count, never a duration (docs/design/forge-web.md, "Performance").
import { render } from "@solidjs/testing-library";
import type { JSX } from "solid-js";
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
});

function mount(ui: () => JSX.Element) {
  const result = render(ui);
  cleanup = result.unmount;
  return result;
}

const nextFrame = () => new Promise((r) => requestAnimationFrame(() => r(null)));

/** Pixels a canvas has painted (any alpha). */
function painted(canvas: HTMLCanvasElement): number {
  const ctx = canvas.getContext("2d") as CanvasRenderingContext2D;
  const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
  let n = 0;
  for (let i = 3; i < data.length; i += 4) if (data[i]) n++;
  return n;
}

function mouse(target: EventTarget, type: string, x: number, y: number, extra: MouseEventInit = {}) {
  target.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, button: 0, ...extra }));
}
const centre = (el: Element) => {
  const r = el.getBoundingClientRect();
  return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
};
import { OVERSCAN } from "../foundation/virtual.ts";
import { timelineRig as rig } from "../scale.test-util.ts";
import { Timeline, type TimelineTrack } from "./Timeline.tsx";

const HEIGHT = 320;
const WIDTH = 900;
const HEADER = 176;
/** Rows the scroller (HEIGHT − transport − ruler) plus overscan can show, one partial each end. */
const ROWS = Math.ceil((HEIGHT + 2 * OVERSCAN) / 20) + 2;

describe("Timeline at scale", () => {
  test("2 200 tracks × 1 200 keys mount the rows and keys in view, and scrolling swaps them", async () => {
    const tracks = rig(200, 2400, 2);
    const r = mount(() => (
      <div style={{ width: `${WIDTH}px` }}>
        <Timeline tracks={tracks} length={2400} height={HEIGHT} />
      </div>
    ));
    const rows = () => r.container.querySelectorAll("[data-vrow]").length;
    const keys = () => r.container.querySelectorAll("[data-key]").length;
    await expect.poll(rows).toBeLessThanOrEqual(ROWS);
    expect(rows()).toBeGreaterThan(5);
    // 6 px per frame: the view plus overscan each side spans this many frames, a key every 2.
    const perRow = Math.ceil((WIDTH - HEADER + 2 * OVERSCAN) / 6 / 2) + 3;
    await expect.poll(keys).toBeLessThanOrEqual(rows() * perRow);
    expect(keys()).toBeGreaterThan(rows() * 20);
    const box = r.getByRole("application");
    box.scrollTop = 20 * 1500;
    box.scrollLeft = 6 * 1200;
    await expect.poll(() => r.container.querySelector('[data-track="b0"]')).toBeNull();
    expect(r.container.querySelector('[data-track="b136.3"]')).toBeTruthy();
    expect(rows()).toBeLessThanOrEqual(ROWS);
    await expect.poll(() => r.container.querySelector('[data-track="b136.3"] [data-key="1200"]')).toBeTruthy();
    expect(r.container.querySelector('[data-track="b136.3"] [data-key="0"]')).toBeNull();
    expect(keys()).toBeLessThanOrEqual(rows() * perRow);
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
    const tracks = rig(200, 2400, 2).map((t) => (t.keys ? { ...t, keys: counted(t.keys) } : t));
    const r = mount(() => (
      <div style={{ width: `${WIDTH}px` }}>
        <Timeline tracks={tracks} length={2400} height={HEIGHT} />
      </div>
    ));
    await expect.poll(() => r.container.querySelectorAll("[data-key]").length).toBeGreaterThan(100);
    await nextFrame();
    // In view: at most ROWS rows, each channel's sorted check reading its 1 201 keys twice, the
    // groups those rows meet (a group is 11 rows) whose summaries read their ten channels once,
    // and each row's binary searches and mounted keys. All of it, as before, is over 4.8 M.
    const groups = Math.ceil(ROWS / 11) + 1;
    expect(reads).toBeLessThan(ROWS * 2 * 1201 + groups * 10 * 1201 + ROWS * 200);
  });

  test("below 1 px per frame a row mounts at most one key per pixel", async () => {
    const tracks = rig(3, 2400, 1);
    const r = mount(() => (
      <div style={{ width: `${WIDTH}px` }}>
        <Timeline tracks={tracks} length={2400} height={HEIGHT} zoom={0.5} />
      </div>
    ));
    const row = () => r.container.querySelector('[data-track="b0.0"]') as HTMLElement;
    await expect.poll(() => row()?.querySelectorAll("[data-key]").length ?? 0).toBeGreaterThan(100);
    const n = row().querySelectorAll("[data-key]").length;
    // 2401 keys at 0.5 px each: the visible ones fall on ≤ (view + overscan) pixels.
    expect(n).toBeLessThanOrEqual(WIDTH - HEADER + 2 * OVERSCAN + 2);
    expect(n).toBeLessThan(2401 / 1.5);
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
