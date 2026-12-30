// The editor surfaces at scale: NodeCanvas at 2 000 nodes (node drag, pan), ZoneTimeline at
// 2 000 frames (wheel zoom, hover) and the Timeline rig (2 200 tracks × 1 200 keys: scroll, key
// drop). Budget: one 60 Hz frame (16.7 ms) of main-thread time per operation
// (docs/design/forge-web.md, "Performance").

import { createSignal } from "solid-js";
import { beforeAll, test } from "vitest";
import { NodeCanvas } from "../packages/forge-solid/src/graph/NodeCanvas.tsx";
import { ZoneTimeline } from "../packages/forge-solid/src/profiler/ZoneTimeline.tsx";
import { graphGrid, profCapture, timelineRig } from "../packages/forge-solid/src/scale.test-util.ts";
import { Timeline } from "../packages/forge-solid/src/timeline/Timeline.tsx";
import { loadForge, type Mounted, measure, mount, mouse, scrollTo, settle } from "./harness.tsx";

beforeAll(loadForge);

const centre = (el: Element) => {
  const r = el.getBoundingClientRect();
  return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
};

test("NodeCanvas", async ({ bench }) => {
  const g = graphGrid(40, 50);
  const canvas = () => (
    <NodeCanvas defaultGraph={g} defaultView={{ x: 0, y: 0, zoom: 1 }} style={{ width: "800px", height: "500px" }} />
  );
  let m: Mounted | undefined;
  await measure(bench, "nodecanvas.2k.mount.frame", () => {
    m = mount(canvas);
  }, { iterations: 15, afterEach: () => m?.dispose() });

  m = mount(canvas);
  await settle();
  // A node held by its title bar and dragged back and forth: its wires follow every move.
  const node = m.el.querySelector('[data-node-id="n1_1"]') as HTMLElement;
  const at = { x: centre(node).x, y: node.getBoundingClientRect().top + 10 };
  mouse(node, "mousedown", at.x, at.y);
  let flip = false;
  await measure(bench, "nodecanvas.2k.drag.frame", () => {
    flip = !flip;
    mouse(window, "mousemove", at.x + (flip ? 60 : 0), at.y + (flip ? 40 : 0));
  });
  mouse(window, "mouseup", at.x, at.y);
  await settle();

  // A middle-button pan swinging far enough that the nodes in view are swapped each time.
  const root = m.el.querySelector("[data-node-canvas]") as HTMLElement;
  const r = root.getBoundingClientRect();
  const x0 = r.left + 400;
  const y0 = r.top + 250;
  mouse(root, "mousedown", x0, y0, { button: 1 });
  flip = false;
  await measure(bench, "nodecanvas.2k.pan.frame", () => {
    flip = !flip;
    mouse(window, "mousemove", x0 - (flip ? 1500 : 0), y0 - (flip ? 1000 : 0));
  });
  mouse(window, "mouseup", x0, y0);
  m.dispose();
});

test("ZoneTimeline", async ({ bench }) => {
  const cap = profCapture(2000, 11);
  const ui = () => (
    <div style={{ width: "1000px" }}>
      <ZoneTimeline threads={cap.threads} frames={cap.frames} />
    </div>
  );
  let m: Mounted | undefined;
  await measure(bench, "zonetimeline.2k.mount.frame", () => {
    m = mount(ui);
  }, { afterEach: () => m?.dispose() });

  m = mount(ui);
  await settle();
  const host = (m.el.querySelector("[data-zt-base]") as HTMLElement).parentElement as HTMLElement;
  const box = host.getBoundingClientRect();
  let flip = false;
  await measure(bench, "zonetimeline.2k.zoom.frame", () => {
    flip = !flip;
    host.dispatchEvent(
      new WheelEvent("wheel", { bubbles: true, cancelable: true, clientX: box.left + 500, clientY: box.top + 60, deltaY: flip ? -100 : 100 }),
    );
  });
  // Over Main's depth-1 row, alternating between two zones.
  flip = false;
  await measure(bench, "zonetimeline.2k.hover.frame", () => {
    flip = !flip;
    mouse(host, "mousemove", box.left + (flip ? 300 : 700), box.top + 32 + 18 + 18 + 5);
  });
  m.dispose();
});

test("Timeline rig", async ({ bench }) => {
  const rig = timelineRig(200, 2400, 2);
  const [tracks, setTracks] = createSignal(rig);
  const ui = () => (
    <div style={{ width: "900px" }}>
      <Timeline tracks={tracks()} length={2400} height={320} onChange={setTracks} />
    </div>
  );
  let m: Mounted | undefined;
  await measure(bench, "timeline.rig.mount.frame", () => {
    m = mount(ui);
  }, { afterEach: () => m?.dispose() });

  m = mount(ui);
  await settle();
  const box = m.el.querySelector('[role="application"]') as HTMLElement;
  // A wheel notch (40 px) at a time, as scrolling through the rig goes: a couple of rows swap.
  let step = 0;
  await measure(bench, "timeline.rig.vstep.frame", () => {
    step++;
    scrollTo(box, 20 * 700 + (step % 2) * 40);
  });
  step = 0;
  await measure(bench, "timeline.rig.hstep.frame", () => {
    step++;
    scrollTo(box, 20 * 700, 6 * 600 + (step % 2) * 40);
  });
  scrollTo(box, 0, 0);
  await settle();
  // A jump of a whole view and more (a scrollbar drag, Home/End): every mounted row and key swaps.
  let flip = false;
  await measure(bench, "timeline.rig.vscroll.frame", () => {
    flip = !flip;
    scrollTo(box, flip ? 20 * 1500 : 0);
  });
  flip = false;
  await measure(bench, "timeline.rig.hscroll.frame", () => {
    flip = !flip;
    scrollTo(box, 0, flip ? 6 * 1200 : 0);
  });
  scrollTo(box, 0, 0);
  await settle();

  // Pick one key up and drop it a frame later, then back: each drop is an edit of the whole rig
  // through onChange, as an app holding the tracks would see it.
  let t = 10;
  await measure(bench, "timeline.rig.drop.frame", () => {
    const lane = m?.el.querySelector('[data-track="b0.0"] [data-tl-lane]') as HTMLElement;
    const b = lane.getBoundingClientRect();
    // Frame t's centre: 10 px of padding, 6 px a frame.
    const p = { x: b.left + 10 + (t + 0.5) * 6, y: b.top + b.height / 2 };
    const d = t === 10 ? 1 : -1;
    mouse(lane, "mousedown", p.x, p.y);
    mouse(window, "mousemove", p.x + 6 * d, p.y);
    mouse(window, "mouseup", p.x + 6 * d, p.y);
    t += d;
  });
  m.dispose();
});

// The most keys a view can hold: one on every frame, a pixel apart. Dragging one redraws them all.
test("Timeline dense", async ({ bench }) => {
  const m = mount(() => (
    <div style={{ width: "900px" }}>
      <Timeline tracks={timelineRig(20, 2400, 1)} length={2400} height={320} zoom={1} onChange={() => {}} />
    </div>
  ));
  await settle();
  const lane = m.el.querySelector('[data-track="b0.0"] [data-tl-lane]') as HTMLElement;
  const b = lane.getBoundingClientRect();
  const x = b.left + 10 + 300.5;
  mouse(lane, "mousedown", x, b.top + b.height / 2);
  let step = 0;
  await measure(bench, "timeline.dense.drag.frame", () => {
    step++;
    mouse(window, "mousemove", x + 20 + (step % 2), b.top);
  });
  mouse(window, "mouseup", x, b.top);
  const box = m.el.querySelector('[role="application"]') as HTMLElement;
  await measure(bench, "timeline.dense.hscroll.frame", () => {
    step++;
    scrollTo(box, 0, step % 2 ? 1200 : 0);
  });
  m.dispose();
});
