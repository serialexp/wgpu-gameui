import React from "react";

// Touch master–detail. Wide (≥ breakpoint): list column + detail side by side, split by a carved seam.
// Narrow: one pane at a time — `showDetail` pushes the detail over the list (back = onBack in its AppBar).
// Each pane brings its own AppBar; SplitView owns only geometry.
export function SplitView({ master, detail, showDetail = false, masterWidth = 300, breakpoint = 700, empty }) {
  const ref = React.useRef(null);
  const [w, setW] = React.useState(1024);
  React.useLayoutEffect(() => {
    if (!ref.current) return;
    const ro = new ResizeObserver(([e]) => setW(e.contentRect.width));
    ro.observe(ref.current);
    return () => ro.disconnect();
  }, []);
  const wide = w >= breakpoint;
  const pane = { minWidth: 0, minHeight: 0, display: "flex", flexDirection: "column", overflow: "hidden" };
  if (!wide) return (
    <div ref={ref} data-split="stack" style={{ flex: 1, minHeight: 0, position: "relative", display: "flex", flexDirection: "column", overflow: "hidden" }}>
      <div aria-hidden={showDetail || undefined} style={{ ...pane, position: "absolute", inset: 0, transform: showDetail ? "translateX(-25%)" : "none", transition: "transform 240ms cubic-bezier(.2,.8,.2,1)" }}>{master}</div>
      <div style={{ ...pane, position: "absolute", inset: 0, background: "var(--surface-app)", transform: showDetail ? "none" : "translateX(100%)", transition: "transform 240ms cubic-bezier(.2,.8,.2,1)", boxShadow: showDetail ? "-12px 0 24px rgba(0,0,0,0.45)" : "none" }}>{showDetail ? detail : null}</div>
    </div>
  );
  return (
    <div ref={ref} data-split="side" style={{ flex: 1, minHeight: 0, display: "flex", overflow: "hidden" }}>
      <div style={{ ...pane, width: typeof masterWidth === "number" ? masterWidth + "px" : masterWidth, flex: "none", borderRight: "1px solid #040506", boxShadow: "1px 0 0 rgba(255,255,255,0.04)" }}>{master}</div>
      <div style={{ ...pane, flex: 1 }}>{detail || empty || null}</div>
    </div>
  );
}
