// CurveEditor and GradientRamp map the pointer through measured boxes: Chromium.

import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { afterEach, describe, expect, test } from "vitest";
import { CurveEditor, type CurvePoint } from "./CurveEditor.tsx";
import { GradientRamp, type GradientStop, gradientCss } from "./GradientRamp.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

describe("CurveEditor", () => {
  test("click empty space adds a key in x order; drag moves it; double-click deletes it", () => {
    const [pts, setPts] = createSignal<CurvePoint[]>([
      [0, 0],
      [1, 1],
    ]);
    const result = render(() => (
      <div style={{ width: "200px" }}>
        <CurveEditor points={pts()} onChange={setPts} height={100} />
      </div>
    ));
    cleanup = result.unmount;
    const box = result.container.firstElementChild?.firstElementChild as HTMLElement;
    const r = box.getBoundingClientRect();
    // The grid span is background: a press on it adds.
    const grid = box.querySelector('[data-bg="1"]') as HTMLElement;
    fireEvent.mouseDown(grid, { clientX: r.left + r.width / 2, clientY: r.top + r.height / 4 });
    fireEvent.mouseUp(window);
    expect(pts()).toHaveLength(3);
    expect(pts()[1][0]).toBeCloseTo(0.5, 1);
    expect(pts()[1][1]).toBeCloseTo(0.75, 1);
    // The new key is selected (the white plate).
    const key = () => box.querySelector('[data-curve-key="1"]') as HTMLElement;
    expect(key().style.background).toContain("rgb(255, 255, 255)");
    // A press on a key drags it and adds nothing.
    fireEvent.mouseDown(key(), { clientX: r.left + r.width / 2, clientY: r.top + r.height / 4 });
    fireEvent.mouseMove(window, { clientX: r.left + r.width * 0.25, clientY: r.bottom + 40 });
    fireEvent.mouseUp(window);
    expect(pts()).toHaveLength(3);
    expect(pts()[1][0]).toBeCloseTo(0.25, 1);
    expect(pts()[1][1]).toBe(0);
    expect(key().style.left).toBe(`${pts()[1][0] * 100}%`);
    // A move after the drag ended does nothing.
    fireEvent.mouseMove(window, { clientX: r.right, clientY: r.top });
    expect(pts()[1][0]).toBeCloseTo(0.25, 1);
    fireEvent.dblClick(key());
    expect(pts()).toEqual([
      [0, 0],
      [1, 1],
    ]);
  });

  test("the fill under the curve only draws with keys", () => {
    const [pts, setPts] = createSignal<CurvePoint[]>([]);
    const result = render(() => <CurveEditor points={pts()} onChange={setPts} />);
    cleanup = result.unmount;
    expect(result.container.querySelector("[data-curve-fill]")).toBeNull();
    setPts([
      [0, 0.5],
      [1, 0.5],
    ]);
    const fill = result.container.querySelector<HTMLElement>("[data-curve-fill]") as HTMLElement;
    expect(fill.style.clipPath).toContain("0% 50%");
  });
});

describe("GradientRamp", () => {
  test("the bar paints the stops sorted; dragging a stop selects it and moves it", () => {
    const [stops, setStops] = createSignal<GradientStop[]>([
      { at: 0.8, color: "#ffffff" },
      { at: 0.2, color: "#000000" },
    ]);
    const [sel, setSel] = createSignal<number | undefined>();
    const result = render(() => (
      <div style={{ width: "200px" }}>
        <GradientRamp stops={stops()} onChange={setStops} selected={sel()} onSelect={setSel} />
      </div>
    ));
    cleanup = result.unmount;
    expect(gradientCss(stops())).toBe("linear-gradient(90deg, #000000 20.0%, #ffffff 80.0%)");
    const bar = result.container.querySelector("[data-ramp-bar]") as HTMLElement;
    const r = bar.parentElement?.getBoundingClientRect() as DOMRect;
    const stop = result.container.querySelector('[data-ramp-stop="0"]') as HTMLElement;
    fireEvent.mouseDown(stop, { clientX: r.left + r.width * 0.8, clientY: r.bottom });
    expect(sel()).toBe(0);
    fireEvent.mouseMove(window, { clientX: r.left - 30, clientY: r.bottom });
    fireEvent.mouseUp(window);
    expect(stops()[0].at).toBe(0);
    expect(stop.style.left).toBe("0%");
    // The stop was moved, not re-created: the same node.
    expect(result.container.querySelector('[data-ramp-stop="0"]')).toBe(stop);
  });
});
