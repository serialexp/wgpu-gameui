import React from "react";
import { hudGlass } from "./HudBar.jsx";

const AX = [
  { id: "x", v: [1, 0, 0], c: "var(--axis-x)" },
  { id: "y", v: [0, 1, 0], c: "var(--axis-y)" },
  { id: "z", v: [0, 0, 1], c: "var(--axis-z)" },
];
const rad = d => d * Math.PI / 180;
// Y-up. yaw spins about Y, pitch tilts about the camera's X. Returns screen x/y (y down) and depth (toward viewer +).
export function project([x, y, z], yaw, pitch) {
  const cy = Math.cos(rad(yaw)), sy = Math.sin(rad(yaw)), cp = Math.cos(rad(pitch)), sp = Math.sin(rad(pitch));
  const x1 = x * cy - z * sy, z1 = x * sy + z * cy;
  const y2 = y * cp - z1 * sp, z2 = y * sp + z1 * cp;
  return { x: x1, y: -y2, d: z2 };
}

// Orientation gizmo for a viewport corner. Click an axis knob to look down it; drag the disc to orbit.
export function ViewGizmo({ yaw = 35, pitch = 25, ortho = false, view, onSnap, onOrbit, onToggleOrtho, size = 84 }) {
  const [hov, setHov] = React.useState(null);
  const [over, setOver] = React.useState(false);
  const [drag, setDrag] = React.useState(false);
  const R = size / 2 - 11, C = size / 2;
  const knobs = [];
  AX.forEach(a => [1, -1].forEach(s => { const p = project(a.v.map(n => n * s), yaw, pitch); knobs.push({ key: (s > 0 ? "+" : "-") + a.id, a, s, ...p }); }));
  knobs.sort((m, n) => m.d - n.d);
  const down = e => {
    if (e.button !== 0) return;
    e.preventDefault();
    let lx = e.clientX, ly = e.clientY, moved = false; const k = hov;
    const move = ev => { const dx = ev.clientX - lx, dy = ev.clientY - ly; if (!moved && Math.abs(dx) + Math.abs(dy) < 3) return; moved = true; setDrag(true); lx = ev.clientX; ly = ev.clientY; onOrbit && onOrbit(dx * 0.6, dy * 0.6); };
    const up = () => { window.removeEventListener("mousemove", move); window.removeEventListener("mouseup", up); setDrag(false); if (!moved && k && onSnap) onSnap(k); };
    window.addEventListener("mousemove", move); window.addEventListener("mouseup", up);
  };
  return (
    <div style={{ display: "inline-flex", flexDirection: "column", alignItems: "center", gap: "4px", userSelect: "none" }}>
      <div onMouseDown={down} onMouseEnter={() => setOver(true)} onMouseLeave={() => { setOver(false); setHov(null); }}
        style={{ position: "relative", width: size + "px", height: size + "px", borderRadius: "50%", cursor: drag ? "grabbing" : hov ? "pointer" : "grab",
          background: over || drag ? "rgba(16,20,24,0.5)" : "transparent", boxShadow: over || drag ? "inset 0 0 0 1px rgba(255,255,255,0.06)" : "none", transition: "background var(--dur-fast, 120ms)" }}>
        {knobs.map(k => {
          const x = C + k.x * R, y = C + k.y * R, pos = k.s > 0, h = hov === k.key, back = k.d < -0.05;
          const len = Math.hypot(k.x, k.y) * R, ang = Math.atan2(k.y, k.x) * 180 / Math.PI, r = pos ? 8 : 6;
          return (
            <React.Fragment key={k.key}>
              {pos ? <span style={{ position: "absolute", left: C + "px", top: C - 1 + "px", width: Math.max(0, len - r) + "px", height: "2px", background: k.a.c, transformOrigin: "0 50%", transform: "rotate(" + ang + "deg)", opacity: back ? 0.55 : 1, pointerEvents: "none" }}></span> : null}
              <span onMouseEnter={() => setHov(k.key)} onMouseLeave={() => setHov(null)} title={"View along " + k.key.toUpperCase()}
                style={{ position: "absolute", left: x - r + "px", top: y - r + "px", width: r * 2 + "px", height: r * 2 + "px", boxSizing: "border-box", borderRadius: "50%",
                  display: "flex", alignItems: "center", justifyContent: "center", fontFamily: "var(--font-mono)", fontSize: "9px", fontWeight: 700, color: "#0a0d0f",
                  background: pos ? k.a.c : "rgba(10,13,15,0.75)", border: pos ? "1px solid rgba(0,0,0,0.55)" : "1.5px solid " + k.a.c,
                  boxShadow: h ? "0 0 0 2px #f1f5f9, 0 0 8px rgba(255,255,255,0.4)" : "0 1px 2px rgba(0,0,0,0.6)", opacity: back && !h ? 0.6 : 1 }}>
                {pos ? k.a.id.toUpperCase() : h ? <span style={{ color: k.a.c, fontSize: "8px" }}>{"−" + k.a.id.toUpperCase()}</span> : null}
              </span>
            </React.Fragment>
          );
        })}
      </div>
      <span onClick={onToggleOrtho} title={onToggleOrtho ? (ortho ? "Switch to perspective" : "Switch to orthographic") : undefined}
        style={{ ...hudGlass, padding: "1px 6px", cursor: onToggleOrtho ? "pointer" : "default", fontFamily: "var(--font-mono)", fontSize: "8.5px", letterSpacing: "0.12em", textTransform: "uppercase", color: "var(--ink-muted)", whiteSpace: "nowrap" }}>
        {(view ? view + " · " : "") + (ortho ? "Ortho" : "Persp")}
      </span>
    </div>
  );
}
