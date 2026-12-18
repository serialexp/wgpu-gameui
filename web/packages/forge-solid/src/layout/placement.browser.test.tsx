// Sheet placement needs real layout: Chromium.

import { render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { afterEach, expect, test } from "vitest";
import { sx } from "../foundation/sx.ts";
import { type PlacementOptions, useSheetPlacement } from "./placement.ts";

let cleanup: (() => void) | undefined;
afterEach(() => cleanup?.());

/** An anchor at (left, top) of the viewport with a 150×h sheet in it. */
function mount(left: number, top: number, sheetHeight: number, options: PlacementOptions = {}) {
  const [open, setOpen] = createSignal(true);
  const [anchorTop, setAnchorTop] = createSignal(top);
  let api!: ReturnType<typeof useSheetPlacement>;
  const Probe = () => {
    api = useSheetPlacement(open, options);
    const [ref, style] = api;
    return (
      <div
        style={sx({ position: "fixed", left, top: anchorTop(), width: 60, height: 20 })}
      >
        <div ref={ref} data-testid="sheet" style={sx(style(), { width: 150, height: sheetHeight })} />
      </div>
    );
  };
  const result = render(() => <Probe />);
  cleanup = result.unmount;
  return { side: api[2], style: api[1], setOpen, setAnchorTop, sheet: result.getByTestId("sheet") };
}

test("a dropdown opens below, or above when only above has room", () => {
  const vh = window.innerHeight;
  expect(mount(20, 20, 100).side()).toBe("down");
  cleanup?.();
  const low = mount(20, vh - 40, 100);
  expect(low.side()).toBe("up");
  const rect = low.sheet.getBoundingClientRect();
  expect(rect.bottom).toBeLessThanOrEqual(vh - 40);
});

test("it is re-placed on resize and hidden while closed", () => {
  const vh = window.innerHeight;
  const probe = mount(20, 20, 100);
  expect(probe.side()).toBe("down");
  probe.setAnchorTop(vh - 40);
  expect(probe.side()).toBe("down");
  window.dispatchEvent(new Event("resize"));
  expect(probe.side()).toBe("up");
  probe.setOpen(false);
  expect(probe.side()).toBe(null);
  expect(probe.style().visibility).toBe("hidden");
});

test("a sheet taller than both sides scrolls in the larger one", () => {
  const vh = window.innerHeight;
  const probe = mount(20, 40, vh * 2);
  expect(probe.side()).toBe("down");
  expect(probe.style().overflowY).toBe("auto");
  expect(probe.sheet.getBoundingClientRect().bottom).toBeLessThanOrEqual(vh - 8 + 0.5);
});

test("a sheet near the right edge is nudged inside the window", () => {
  const vw = window.innerWidth;
  const probe = mount(vw - 70, 20, 50);
  expect(probe.sheet.getBoundingClientRect().right).toBeLessThanOrEqual(vw - 8 + 0.5);
});

test("a submenu opens right, or flips left at the right edge", () => {
  expect(mount(20, 20, 100, { axis: "x", gap: 2 }).side()).toBe("right");
  cleanup?.();
  const vw = window.innerWidth;
  const flipped = mount(vw - 70, 20, 100, { axis: "x", gap: 2 });
  expect(flipped.side()).toBe("left");
  expect(flipped.sheet.getBoundingClientRect().right).toBeLessThanOrEqual(vw - 70);
});
