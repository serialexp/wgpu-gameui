// The Profiler group in Chromium: ZoneTimeline's two canvases (hover repaints only the overlay; a
// zoomed-out capture draws a bounded number of rects), and FrameGraph's bar slots, history scroll
// and range drag. Every assertion is a count, never a duration (docs/design/forge-web.md, "Performance").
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
import { createSignal } from "solid-js";
import { FrameGraph } from "./FrameGraph.tsx";
import { type ProfThread, type ProfZone, ZoneTimeline } from "./ZoneTimeline.tsx";

/** Two threads: a long outer zone per frame with `per` children, back to back. */
function capture(frames: number, per: number) {
  const fr: { start: number; end: number }[] = [];
  const main: ProfZone[] = [];
  const work: ProfZone[] = [];
  for (let f = 0; f < frames; f++) {
    const s = f * 16;
    fr.push({ start: s, end: s + 16 });
    main.push({ name: "GameLoop::tick", start: s, end: s + 15, depth: 0, src: "loop.rs:1" });
    for (let i = 0; i < per; i++) main.push({ name: `child ${i % 7}`, start: s + (i * 15) / per, end: s + ((i + 0.8) * 15) / per, depth: 1 });
    work.push({ name: "Job", start: s + 2, end: s + 9, depth: 0 });
  }
  const threads: ProfThread[] = [
    { id: "main", name: "Main", zones: main },
    { id: "w", name: "Worker", zones: work },
  ];
  return { frames: fr, threads, zones: main.length + work.length };
}

function spyCtx(canvas: HTMLCanvasElement) {
  const ctx = canvas.getContext("2d") as CanvasRenderingContext2D;
  return { clear: vi.spyOn(ctx, "clearRect"), fill: vi.spyOn(ctx, "fillRect") };
}

describe("ZoneTimeline", () => {
  test("paints, and hovering repaints only the overlay", async () => {
    const cap = capture(20, 12);
    const r = mount(() => (
      <div style={{ width: "900px" }}>
        <ZoneTimeline threads={cap.threads} frames={cap.frames} />
      </div>
    ));
    const base = r.container.querySelector("[data-zt-base]") as HTMLCanvasElement;
    const over = r.container.querySelector("[data-zt-overlay]") as HTMLCanvasElement;
    await expect.poll(() => painted(base)).toBeGreaterThan(10_000);
    const b = spyCtx(base);
    const o = spyCtx(over);
    const host = base.parentElement as HTMLElement;
    const box = host.getBoundingClientRect();
    // Over the depth-1 row of Main, across several zones.
    for (let x = 100; x < 700; x += 50) mouse(host, "mousemove", box.left + x, box.top + 32 + 18 + 18 + 5);
    await nextFrame();
    expect(b.clear).not.toHaveBeenCalled();
    expect(o.clear.mock.calls.length).toBeGreaterThan(3);
    expect(r.container.querySelector("[data-zt-tip]")?.textContent).toContain("Self");
  });

  test("a click selects a zone; a click on a lane header collapses the lane", async () => {
    const cap = capture(4, 3);
    const onSelect = vi.fn();
    const r = mount(() => (
      <div style={{ width: "800px" }}>
        <ZoneTimeline threads={cap.threads} frames={cap.frames} onSelect={onSelect} />
      </div>
    ));
    const base = r.container.querySelector("[data-zt-base]") as HTMLCanvasElement;
    await expect.poll(() => painted(base)).toBeGreaterThan(1000);
    const host = base.parentElement as HTMLElement;
    const box = host.getBoundingClientRect();
    const h0 = box.height;
    mouse(host, "mousedown", box.left + 60, box.top + 32 + 18 + 5);
    mouse(window, "mouseup", box.left + 60, box.top + 32 + 18 + 5);
    expect(onSelect.mock.calls[0][0]?.name).toBe("GameLoop::tick");
    expect(onSelect.mock.calls[0][1]?.name).toBe("Main");
    mouse(host, "mousedown", box.left + 60, box.top + 32 + 5);
    mouse(window, "mouseup", box.left + 60, box.top + 32 + 5);
    await expect.poll(() => host.getBoundingClientRect().height).toBe(h0 - 18);
  });

  test("a whole capture of 300 000 zones in view draws a bounded number of rects", async () => {
    const cap = capture(1000, 300);
    const r = mount(() => (
      <div style={{ width: "1000px" }}>
        <ZoneTimeline threads={cap.threads} frames={cap.frames} />
      </div>
    ));
    const base = r.container.querySelector("[data-zt-base]") as HTMLCanvasElement;
    const real = HTMLCanvasElement.prototype.getContext;
    expect(cap.zones).toBeGreaterThan(300_000);
    await expect.poll(() => painted(base)).toBeGreaterThan(10_000);
    // Repaint by zooming a notch and count what the base layer drew.
    const b = spyCtx(base);
    const host = base.parentElement as HTMLElement;
    const box = host.getBoundingClientRect();
    host.dispatchEvent(new WheelEvent("wheel", { bubbles: true, cancelable: true, clientX: box.left + 500, clientY: box.top + 60, deltaY: -1 }));
    await expect.poll(() => b.clear.mock.calls.length).toBeGreaterThan(0);
    // Three depth rows of 1000 px: each run or zone costs ≤ 2 rects, plus frames and ruler.
    expect(b.fill.mock.calls.length).toBeLessThan(20_000);
    expect(real).toBe(HTMLCanvasElement.prototype.getContext);
  });
});

describe("FrameGraph", () => {
  const frames = Array.from({ length: 1000 }, (_, i) => 12 + (i % 17));

  test("mounts one bar slot per visible column and scrolls history with the wheel", async () => {
    const r = mount(() => (
      <div style={{ width: "500px" }}>
        <FrameGraph frames={frames} />
      </div>
    ));
    // (500 + 1 gap) / 5 px columns.
    await expect.poll(() => r.container.querySelectorAll("[data-fg-bar]").length).toBe(100);
    const live = r.getByText("Live").closest("button") as HTMLButtonElement;
    expect(live.disabled).toBe(true);
    const surface = r.container.querySelector("[style*='col-resize']") as HTMLElement;
    surface.dispatchEvent(new WheelEvent("wheel", { bubbles: true, cancelable: true, deltaY: 120 }));
    await expect.poll(() => r.queryByText("Back to live")).toBeTruthy();
    expect(r.container.querySelectorAll("[data-fg-bar]").length).toBe(100);
    expect(r.container.textContent).toContain("Frames 890–989");
  });

  test("a wheel scroll away from the range stays put when the parent passes an equal range again", async () => {
    const [range, setRange] = createSignal<[number, number]>([995, 998]);
    const r = mount(() => (
      <div style={{ width: "500px" }}>
        <FrameGraph frames={frames} range={range()} />
      </div>
    ));
    await expect.poll(() => r.container.querySelectorAll("[data-fg-bar]").length).toBe(100);
    const surface = r.container.querySelector("[style*='col-resize']") as HTMLElement;
    for (let i = 0; i < 20; i++) surface.dispatchEvent(new WheelEvent("wheel", { bubbles: true, cancelable: true, deltaY: 120 }));
    await expect.poll(() => r.queryByText("Back to live")).toBeTruthy();
    setRange([995, 998]);
    await nextFrame();
    expect(r.queryByText("Back to live")).toBeTruthy();
    // A range that moved does scroll it into view.
    setRange([996, 999]);
    await expect.poll(() => r.queryByText("Live")).toBeTruthy();
  });

  test("a drag across bars reports the frame range", async () => {
    const onRange = vi.fn();
    const r = mount(() => (
      <div style={{ width: "500px" }}>
        <FrameGraph frames={frames} onRangeChange={onRange} />
      </div>
    ));
    await expect.poll(() => r.container.querySelectorAll("[data-fg-bar]").length).toBe(100);
    const surface = r.container.querySelector("[style*='col-resize']") as HTMLElement;
    const box = surface.getBoundingClientRect();
    mouse(surface, "mousedown", box.left + 12, box.top + 10);
    mouse(window, "mousemove", box.left + 40, box.top + 10);
    expect(r.container.querySelector("[data-fg-wash]")).toBeTruthy();
    mouse(window, "mouseup", box.left + 40, box.top + 10);
    expect(onRange).toHaveBeenCalledWith([902, 909]);
  });
});
