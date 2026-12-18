import React from "react";

// Pointer capture on window so a fast drag cannot outrun the element.
export function useDrag(onMove) {
  const [dragging, setDragging] = React.useState(false);
  const cb = React.useRef(onMove); cb.current = onMove;
  React.useEffect(() => {
    if (!dragging) return;
    const move = e => cb.current(e);
    const up = () => setDragging(false);
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
    return () => { window.removeEventListener("mousemove", move); window.removeEventListener("mouseup", up); };
  }, [dragging]);
  return [dragging, (e) => { setDragging(true); cb.current(e); }];
}
