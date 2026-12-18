// The gizmo's rotate drag measures its own box and the HUD keys size from layout: Chromium.

import { fireEvent, render } from "@solidjs/testing-library";
import { afterEach, describe, expect, test } from "vitest";
import { HudBar, HudKey } from "./HudBar.tsx";
import { type TransformEvent, TransformGizmo } from "./TransformGizmo.tsx";
import { project } from "./ViewGizmo.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

describe("HudKey", () => {
  test("a single glyph is a 20px square; text sizes from its padding", () => {
    const result = render(() => (
      <HudBar>
        <HudKey title="Grid">#</HudKey>
        <HudKey title="Snap">Snap</HudKey>
      </HudBar>
    ));
    cleanup = result.unmount;
    const glyph = result.getByTitle("Grid").getBoundingClientRect();
    const text = result.getByTitle("Snap").getBoundingClientRect();
    expect(glyph.width).toBe(20);
    expect(glyph.height).toBe(20);
    expect(text.width).toBeGreaterThan(20);
  });
});

describe("TransformGizmo", () => {
  function gizmo(mode: "move" | "rotate", yaw: number, pitch: number) {
    const events: TransformEvent[] = [];
    const onTransform = (e: TransformEvent) => events.push(e);
    const result = render(() => (
      <div style={{ position: "relative", width: "400px", height: "400px" }}>
        <TransformGizmo mode={mode} x={200} y={200} yaw={yaw} pitch={pitch} snap={{ rotate: 15 }} onTransform={onTransform} />
      </div>
    ));
    cleanup = result.unmount;
    const svg = result.container.querySelector("svg") as SVGSVGElement;
    const box = svg.getBoundingClientRect();
    return { ...result, events, svg, cx: box.left + box.width / 2, cy: box.top + box.height / 2 };
  }

  test("the pivot is the svg's centre at (x, y)", () => {
    const g = gizmo("move", 35, 25);
    const parent = (g.svg.parentElement as HTMLElement).getBoundingClientRect();
    expect(g.cx - parent.left).toBeCloseTo(200, 3);
    expect(g.cy - parent.top).toBeCloseTo(200, 3);
  });

  test("axis handles paint back to front", () => {
    const g = gizmo("move", 35, 25);
    const drawn = Array.from(g.svg.querySelectorAll("g[data-gizmo-handle]")).map((e) => e.getAttribute("data-gizmo-handle"));
    const want = ["x", "y", "z"]
      .map((id, i) => ({ id, d: project([0, 1, 2].map((j) => (j === i ? 1 : 0)), 35, 25).d }))
      .sort((a, b) => a.d - b.d)
      .map((a) => a.id);
    expect(drawn).toEqual(want);
  });

  test("a ring drag turns about the axis by the swept screen angle, snapped, with the wedge from the grab point", () => {
    // Camera down -Z: the Z ring is a face-on circle of radius `size` (92) round the pivot.
    const g = gizmo("rotate", 0, 0);
    const ring = g.svg.querySelector('[data-gizmo-handle="z"]') as SVGGElement;
    const R = 92;
    fireEvent.mouseDown(ring, { button: 0, clientX: g.cx + R, clientY: g.cy });
    // A quarter turn clockwise on screen (y down) is −90° about +Z (toward the viewer).
    fireEvent.mouseMove(window, { clientX: g.cx + R * Math.cos(0.8), clientY: g.cy + R * Math.sin(0.8) });
    fireEvent.mouseMove(window, { clientX: g.cx + 2, clientY: g.cy + R });
    const drag = g.events.filter((e) => e.phase === "drag").at(-1) as TransformEvent;
    expect(drag.handle).toBe("z");
    expect(drag.value).toBe(-90);
    const wedge = g.svg.querySelector("[data-gizmo-wedge]") as SVGGElement;
    const [start, end] = Array.from(wedge.querySelectorAll("line"));
    const box = g.svg.getBoundingClientRect();
    // The dashed edge runs to the grab point, the solid one to where the snapped sweep ends.
    expect(box.left + Number(start.getAttribute("x2"))).toBeCloseTo(g.cx + R, -0.5);
    expect(box.top + Number(start.getAttribute("y2"))).toBeCloseTo(g.cy, -0.5);
    expect(box.left + Number(end.getAttribute("x2"))).toBeCloseTo(g.cx, -0.5);
    expect(box.top + Number(end.getAttribute("y2"))).toBeCloseTo(g.cy + R, -0.5);
    fireEvent.mouseUp(window);
    expect(g.events.at(-1)).toEqual({ phase: "end", mode: "rotate", handle: "z", value: -90 });
  });
});
