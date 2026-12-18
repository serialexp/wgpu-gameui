import { createRoot } from "solid-js";
import { expect, test } from "vitest";
import { useDrag } from "./useDrag.ts";

const move = (x: number) => window.dispatchEvent(new MouseEvent("mousemove", { clientX: x }));

/** A mounted useDrag: Solid runs a root's effects once its body returns, so
 * the test acts after that, as a user's press would. */
function mounted(seen: number[]) {
  return createRoot((dispose) => {
    const [dragging, start] = useDrag((e) => seen.push(e.clientX));
    return { dragging, start, dispose };
  });
}

test("moves are followed on window from press to release, and only then", () => {
  const seen: number[] = [];
  const drag = mounted(seen);
  move(1);
  expect(seen).toEqual([]);
  drag.start(new MouseEvent("mousedown", { clientX: 2 }));
  expect(drag.dragging()).toBe(true);
  move(3);
  move(4);
  window.dispatchEvent(new MouseEvent("mouseup"));
  expect(drag.dragging()).toBe(false);
  move(5);
  expect(seen).toEqual([2, 3, 4]);
  drag.dispose();
});

test("unmounting mid-drag removes the window listeners", () => {
  const seen: number[] = [];
  const drag = mounted(seen);
  drag.start(new MouseEvent("mousedown", { clientX: 1 }));
  move(2);
  drag.dispose();
  move(3);
  expect(seen).toEqual([1, 2]);
});
