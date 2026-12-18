// Port of components/forms/useDrag.js (Forge DS snapshot 1797569150-6948).
//
// Pointer capture on window so a fast drag cannot outrun the element. A Solid
// component body runs once, so `onMove` is called as given (upstream keeps
// the latest callback in a ref for React's rerenders); a port's callback
// reads its props reactively.

import { type Accessor, createEffect, createSignal, onCleanup } from "solid-js";

export function useDrag(onMove: (e: MouseEvent) => void): [Accessor<boolean>, (e: MouseEvent) => void] {
  const [dragging, setDragging] = createSignal(false);
  createEffect(() => {
    if (!dragging()) return;
    const up = () => setDragging(false);
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", up);
    onCleanup(() => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", up);
    });
  });
  return [
    dragging,
    (e) => {
      setDragging(true);
      onMove(e);
    },
  ];
}
