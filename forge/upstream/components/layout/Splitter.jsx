import React from "react";

// 6px track; grip goes 0.26 → 0.55 on hover → accent + glow while dragging (the only live-drag cue).
export function Splitter({ orientation = "vertical", onDrag }) {
  const [hover, setHover] = React.useState(false);
  const [drag, setDrag] = React.useState(false);
  const cb = React.useRef(onDrag); cb.current = onDrag;
  React.useEffect(() => {
    if (!drag) return;
    const m = e => cb.current && cb.current(e);
    const u = () => setDrag(false);
    window.addEventListener("mousemove", m); window.addEventListener("mouseup", u);
    return () => { window.removeEventListener("mousemove", m); window.removeEventListener("mouseup", u); };
  }, [drag]);
  const v = orientation === "vertical";
  return (
    <div onMouseDown={e => { e.preventDefault(); setDrag(true); }} onMouseEnter={() => setHover(true)} onMouseLeave={() => setHover(false)}
      style={{ flexShrink: 0, display: "flex", alignItems: "center", justifyContent: "center", [v ? "width" : "height"]: "var(--splitter)", cursor: v ? "col-resize" : "row-resize",
        background: v ? "linear-gradient(90deg, #16191b, #0e1113)" : "linear-gradient(180deg, #16191b, #0e1113)",
        boxShadow: v ? "inset 1px 0 0 #08090a, inset -1px 0 0 #08090a, inset 2px 0 0 #1e2122" : "inset 0 1px 0 #08090a, inset 0 -1px 0 #08090a, inset 0 2px 0 #1e2122" }}>
      <span style={{ [v ? "width" : "height"]: "2px", [v ? "height" : "width"]: "26px", borderRadius: "1px",
        background: drag ? "var(--accent-grip)" : "rgba(255,255,255," + (hover ? 0.55 : 0.26) + ")", boxShadow: drag ? "0 0 7px var(--accent-glow)" : "none" }} />
    </div>
  );
}
