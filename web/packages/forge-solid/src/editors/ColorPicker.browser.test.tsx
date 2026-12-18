// ColorPicker maps the pointer through the plane's and strip's measured boxes: Chromium.

import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { afterEach, describe, expect, test } from "vitest";
import { ColorPicker, type Hsv, hsvHex } from "./ColorPicker.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

describe("hsvHex", () => {
  test("primaries and greys", () => {
    expect(hsvHex(0, 1, 1)).toBe("#FF0000");
    expect(hsvHex(120, 1, 1)).toBe("#00FF00");
    expect(hsvHex(240, 1, 0.5)).toBe("#000080");
    expect(hsvHex(77, 0, 1)).toBe("#FFFFFF");
  });
});

describe("ColorPicker", () => {
  test("dragging the plane sets saturation and value; the hue strip sets hue; the well shows the hex", () => {
    const [v, setV] = createSignal<Hsv>({ h: 0, s: 0, v: 0 });
    const result = render(() => (
      <div style={{ width: "200px" }}>
        <ColorPicker value={v()} onChange={setV} />
      </div>
    ));
    cleanup = result.unmount;
    const sv = result.container.querySelector("[data-cp-sv]")?.parentElement as HTMLElement;
    const hue = result.container.querySelector("[data-cp-hue]")?.parentElement as HTMLElement;
    const r = sv.getBoundingClientRect();
    fireEvent.mouseDown(sv, { clientX: r.left + r.width / 2, clientY: r.top + r.height / 4 });
    expect(v().s).toBeCloseTo(0.5, 1);
    expect(v().v).toBeCloseTo(0.75, 1);
    // The drag follows the pointer past the plane, clamped.
    fireEvent.mouseMove(window, { clientX: r.right + 50, clientY: r.top - 50 });
    expect(v().s).toBe(1);
    expect(v().v).toBe(1);
    fireEvent.mouseUp(window);
    const hr = hue.getBoundingClientRect();
    fireEvent.mouseDown(hue, { clientX: hr.left + hr.width / 3, clientY: hr.top + 2 });
    fireEvent.mouseUp(window);
    expect(v().h).toBeCloseTo(120, -1);
    result.getByText(hsvHex(v().h, v().s, v().v));
    const knob = result.container.querySelector<HTMLElement>("[data-cp-sv]") as HTMLElement;
    expect(knob.style.left).toBe("100%");
    expect(knob.style.top).toBe("0%");
  });
});
