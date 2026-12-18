import React from "react";
import { project } from "./ViewGizmo.jsx";

const AXES = [{ id: "x", c: "var(--axis-x)" }, { id: "y", c: "var(--axis-y)" }, { id: "z", c: "var(--axis-z)" }];
const PLANES = [["x", "y"], ["x", "z"], ["y", "z"]];
const HOT = "var(--accent-match)";
const ID = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const idx = { x: 0, y: 1, z: 2 };
const dot2 = (a, b) => a.x * b.x + a.y * b.y;
const q = (v, s) => s ? Math.round(v / s) * s : v;

// Manipulator drawn at the selection's pivot. Owns hit-testing and drag maths; reports totals since drag start.
export function TransformGizmo({ mode = "move", x = 0, y = 0, yaw = 35, pitch = 25, basis = ID, size = 92, unitsPerPx = 0.02, snap = {}, active: activeP, onTransform, onHover }) {
  const [hov, setHov] = React.useState(null);
  const [drag, setDrag] = React.useState(null);
  const R = size;
  const active = activeP ?? (drag && drag.handle) ?? null;
  // Screen-space image of each (local) axis, in px at full gizmo length. Y down.
  const ax = AXES.map((a, i) => { const p = project(basis[i], yaw, pitch); return { ...a, i, s: { x: p.x * R, y: p.y * R }, d: p.d, len: Math.hypot(p.x, p.y) }; });
  // World vector for a screen delta (inverse of the camera rotation).
  const scr = AXES.map((a, i) => project(ID[i], yaw, pitch));
  const screenToWorld = d => scr.map(p => (p.x * d.x + p.y * d.y) * unitsPerPx);
  const hot = h => active ? active === h : hov === h;
  const P = 26; // padding round the gizmo for caps and the view ring
  const W = (R + P) * 2, C = R + P;
  // Point on the ring perpendicular to local axis i at in-plane angle t (u × v = axis, so +t is a right-hand turn).
  const ringAt = (i, t) => { const u = basis[(i + 1) % 3], v = basis[(i + 2) % 3]; const w = [0, 1, 2].map(j => u[j] * Math.cos(t) + v[j] * Math.sin(t)); const q = project(w, yaw, pitch); return { x: C + q.x * R, y: C + q.y * R, d: q.d }; };
  const ringPts = i => { const out = []; for (let k = 0; k <= 72; k++) out.push(ringAt(i, k / 72 * Math.PI * 2)); return out; };
  // Screen offset of a world/basis move, so the start ghost sits where the pivot was.
  const offOf = (handle, v) => handle === "free"
    ? { x: scr.reduce((a, q, i) => a + q.x * v[i], 0) / unitsPerPx, y: scr.reduce((a, q, i) => a + q.y * v[i], 0) / unitsPerPx }
    : { x: ax.reduce((a, A, i) => a + A.s.x * v[i], 0) / (R * unitsPerPx), y: ax.reduce((a, A, i) => a + A.s.y * v[i], 0) / (R * unitsPerPx) };
  const hover = h => { if (drag) return; setHov(h); onHover && onHover(h); };

  const start = (e, handle) => {
    if (e.button !== 0) return;
    e.preventDefault(); e.stopPropagation();
    const box = e.currentTarget.ownerSVGElement ? e.currentTarget.ownerSVGElement.getBoundingClientRect() : e.currentTarget.getBoundingClientRect();
    const cx = box.left + box.width / 2, cy = box.top + box.height / 2;
    const x0 = e.clientX, y0 = e.clientY, a0 = Math.atan2(y0 - cy, x0 - cx);
    let unwrap = 0, prev = a0;
    const st = { handle, mode, a0 };
    if (mode === "rotate" && handle !== "view") {
      const gx = x0 - cx + C, gy = y0 - cy + C; let best = 1e9;
      for (let k = 0; k < 144; k++) { const t = k / 144 * Math.PI * 2, q = ringAt(idx[handle], t); if (q.d < -0.02) continue; const dd = (q.x - gx) ** 2 + (q.y - gy) ** 2; if (dd < best) { best = dd; st.t0 = t; } }
    }
    setDrag(st);
    const emit = (phase, value) => onTransform && onTransform({ phase, mode, handle, value });
    emit("start", mode === "scale" ? [1, 1, 1] : mode === "rotate" ? 0 : [0, 0, 0]);
    const move = ev => {
      const d = { x: ev.clientX - x0, y: ev.clientY - y0 };
      let value;
      if (mode === "rotate") {
        const a = Math.atan2(ev.clientY - cy, ev.clientX - cx);
        let da = a - prev; if (da > Math.PI) da -= 2 * Math.PI; if (da < -Math.PI) da += 2 * Math.PI;
        unwrap += da; prev = a;
        const k = handle === "view" ? -1 : -Math.sign(ax[idx[handle]].d || 1);
        value = q(unwrap * 180 / Math.PI * k, snap.rotate);
        setDrag({ ...st, sweep: value, k });
      } else if (mode === "move") {
        if (handle === "free") value = screenToWorld(d).map(v => q(v, snap.move));
        else if (handle.length === 1) {
          const a = ax[idx[handle]], t = a.len < 0.05 ? 0 : dot2(d, a.s) / dot2(a.s, a.s) * R * unitsPerPx;
          value = [0, 0, 0]; value[idx[handle]] = q(t, snap.move);
        } else {
          const A = ax[idx[handle[0]]].s, B = ax[idx[handle[1]]].s, det = A.x * B.y - A.y * B.x;
          value = [0, 0, 0];
          if (Math.abs(det) > 1) {
            value[idx[handle[0]]] = q((d.x * B.y - d.y * B.x) / det * R * unitsPerPx, snap.move);
            value[idx[handle[1]]] = q((A.x * d.y - A.y * d.x) / det * R * unitsPerPx, snap.move);
          }
        }
        setDrag({ ...st, off: offOf(handle, value) });
      } else {
        if (handle === "uniform") { const f = q(Math.max(0.01, 1 + (d.x - d.y) / R), snap.scale); value = [f, f, f]; }
        else { const a = ax[idx[handle]], f = q(Math.max(0.01, 1 + (a.len < 0.05 ? 0 : dot2(d, a.s) / dot2(a.s, a.s))), snap.scale); value = [1, 1, 1]; value[idx[handle]] = f; }
        setDrag({ ...st, f: value });
      }
      emit("drag", value);
      st.last = value;
    };
    const up = () => { window.removeEventListener("mousemove", move); window.removeEventListener("mouseup", up); emit("end", st.last ?? (mode === "scale" ? [1, 1, 1] : mode === "rotate" ? 0 : [0, 0, 0])); setDrag(null); };
    window.addEventListener("mousemove", move); window.addEventListener("mouseup", up);
  };

  const H = { pointerEvents: "auto", cursor: drag ? "grabbing" : "pointer" };
  React.useEffect(() => { if (!drag) return; const b = document.body.style.cursor; document.body.style.cursor = "grabbing"; return () => { document.body.style.cursor = b; }; }, [!!drag]);
  const order = [...ax].sort((m, n) => m.d - n.d); // back to front
  const dim = a => a.len < 0.12; // axis points at the camera: fade, don't hide
  const els = [];

  if (mode === "move" || mode === "scale") {
    if (mode === "move") PLANES.forEach(([m, n]) => {
      const A = ax[idx[m]], B = ax[idx[n]], area = Math.abs(A.s.x * B.s.y - A.s.y * B.s.x) / (R * R);
      if (area < 0.08) return; // plane edge-on
      const h = m + n, k = 0.22, l = 0.42, pt = (u, v) => (C + A.s.x * u + B.s.x * v) + "," + (C + A.s.y * u + B.s.y * v);
      const third = AXES.find(a => a.id !== m && a.id !== n).c;
      els.push(<polygon key={"p" + h} points={[pt(k, k), pt(l, k), pt(l, l), pt(k, l)].join(" ")} onMouseDown={e => start(e, h)} onMouseEnter={() => hover(h)} onMouseLeave={() => hover(null)}
        style={{ ...H, fill: hot(h) ? HOT : third, fillOpacity: hot(h) ? 0.55 : 0.28, stroke: hot(h) ? HOT : third, strokeWidth: 1, opacity: active && !hot(h) ? 0.25 : 1 }}></polygon>);
    });
    order.forEach(a => {
      const h = a.id, on = hot(h), off = active && !on, ex = C + a.s.x, ey = C + a.s.y, ang = Math.atan2(a.s.y, a.s.x) * 180 / Math.PI;
      const col = on ? HOT : a.c, op = off ? 0.2 : dim(a) ? 0.35 : 1;
      els.push(<g key={"a" + h} opacity={op} onMouseDown={e => start(e, h)} onMouseEnter={() => hover(h)} onMouseLeave={() => hover(null)} style={H}>
        <line x1={C + a.s.x * 0.16} y1={C + a.s.y * 0.16} x2={ex} y2={ey} stroke="transparent" strokeWidth="14"></line>
        <line x1={C + a.s.x * 0.16} y1={C + a.s.y * 0.16} x2={ex} y2={ey} stroke={col} strokeWidth={on ? 3 : 2} strokeLinecap="round"></line>
        {mode === "move"
          ? <polygon points="0,-5 15,0 0,5" fill={col} stroke="rgba(0,0,0,0.5)" strokeWidth="0.75" transform={"translate(" + ex + "," + ey + ") rotate(" + ang + ")"}></polygon>
          : <rect x="-5" y="-5" width="10" height="10" fill={col} stroke="rgba(0,0,0,0.5)" strokeWidth="0.75" transform={"translate(" + ex + "," + ey + ") rotate(" + ang + ")"}></rect>}
        <text x={ex + a.s.x / (a.len * R || 1) * 24} y={ey + a.s.y / (a.len * R || 1) * 24 + 3.5} textAnchor="middle" style={{ fontFamily: "var(--font-mono)", fontSize: "10px", fontWeight: 700, fill: col, pointerEvents: "none" }}>{h.toUpperCase()}</text>
      </g>);
    });
    const ch = mode === "move" ? "free" : "uniform", on = hot(ch);
    els.push(<rect key="c" x={C - 6} y={C - 6} width="12" height="12" onMouseDown={e => start(e, ch)} onMouseEnter={() => hover(ch)} onMouseLeave={() => hover(null)}
      style={{ ...H, fill: on ? HOT : mode === "scale" ? "rgba(241,245,249,0.85)" : "rgba(241,245,249,0.12)", stroke: on ? HOT : "rgba(241,245,249,0.85)", strokeWidth: 1.25, opacity: active && !on ? 0.25 : 1 }}></rect>);
    if (drag && mode === "move" && drag.off) {
      els.unshift(<g key="ghost" style={{ pointerEvents: "none" }}>
        <line x1={C - drag.off.x} y1={C - drag.off.y} x2={C} y2={C} stroke="rgba(241,245,249,0.5)" strokeWidth="1" strokeDasharray="3 3"></line>
        <circle cx={C - drag.off.x} cy={C - drag.off.y} r="3" fill="none" stroke="rgba(241,245,249,0.6)"></circle>
      </g>);
    }
  }

  if (mode === "rotate") {
    const path = (pts, front) => { let s = "", pen = false; pts.forEach(p => { const vis = front ? p.d >= -0.02 : p.d <= 0.02; if (vis) { s += (pen ? "L" : "M") + p.x.toFixed(1) + " " + p.y.toFixed(1); pen = true; } else pen = false; }); return s; };
    // Back halves first (dim, not grabbable), then front halves.
    AXES.forEach((a, i) => { if (active && !hot(a.id)) return; els.push(<path key={"b" + a.id} d={path(ringPts(i), false)} fill="none" stroke={hot(a.id) ? HOT : a.c} strokeWidth="1.5" opacity="0.28" style={{ pointerEvents: "none" }}></path>); });
    els.push(<circle key="occl" cx={C} cy={C} r={R} fill="rgba(10,13,15,0.12)" stroke="rgba(241,245,249,0.14)" strokeWidth="1" style={{ pointerEvents: "none" }}></circle>);
    const view = hot("view");
    els.push(<g key="vr" onMouseDown={e => start(e, "view")} onMouseEnter={() => hover("view")} onMouseLeave={() => hover(null)} style={H} opacity={active && !view ? 0.2 : 1}>
      <circle cx={C} cy={C} r={R + 14} fill="none" stroke="transparent" strokeWidth="12"></circle>
      <circle cx={C} cy={C} r={R + 14} fill="none" stroke={view ? HOT : "rgba(241,245,249,0.7)"} strokeWidth={view ? 2.5 : 1.5}></circle>
    </g>);
    AXES.forEach((a, i) => {
      const on = hot(a.id), off = active && !on, d = path(ringPts(i), true);
      els.push(<g key={"r" + a.id} onMouseDown={e => start(e, a.id)} onMouseEnter={() => hover(a.id)} onMouseLeave={() => hover(null)} style={H} opacity={off ? 0.2 : 1}>
        <path d={d} fill="none" stroke="transparent" strokeWidth="12"></path>
        <path d={d} fill="none" stroke={on ? HOT : a.c} strokeWidth={on ? 3 : 2} strokeLinecap="round"></path>
      </g>);
    });
    if (drag && drag.sweep !== undefined && drag.sweep !== 0) {
      const sw = drag.sweep * Math.PI / 180, n = Math.max(2, Math.ceil(Math.abs(sw) / (Math.PI / 36))), pts = [];
      const col = drag.handle === "view" ? "rgba(241,245,249,1)" : AXES[idx[drag.handle]].c;
      if (drag.handle === "view") {
        // Screen-space sector on the outer ring (view axis is always face-on).
        const r = R + 14;
        for (let k = 0; k <= n; k++) { const t = drag.a0 + sw * drag.k * k / n; pts.push({ x: C + Math.cos(t) * r, y: C + Math.sin(t) * r }); }
      } else {
        // Sector in the ring's own plane, from the grab angle, projected — sits on the ellipse at any camera.
        const i = idx[drag.handle], t0 = drag.t0 ?? 0;
        for (let k = 0; k <= n; k++) pts.push(ringAt(i, t0 + sw * k / n));
      }
      const P0 = pts[0], P1 = pts[pts.length - 1];
      const d = "M" + C + " " + C + pts.map(q => " L" + q.x.toFixed(1) + " " + q.y.toFixed(1)).join("") + " Z";
      els.unshift(<g key="wedge" style={{ pointerEvents: "none" }}>
        <path d={d} fill={col} fillOpacity="0.16" stroke={col} strokeOpacity="0.6" strokeWidth="1" strokeLinejoin="round"></path>
        <line x1={C} y1={C} x2={P0.x} y2={P0.y} stroke="rgba(241,245,249,0.45)" strokeDasharray="3 3"></line>
        <line x1={C} y1={C} x2={P1.x} y2={P1.y} stroke="rgba(241,245,249,0.9)"></line>
      </g>);
    }
    els.push(<circle key="pv" cx={C} cy={C} r="2.5" fill="rgba(241,245,249,0.9)" style={{ pointerEvents: "none" }}></circle>);
  }

  return (
    <svg width={W} height={W} viewBox={"0 0 " + W + " " + W}
      style={{ position: "absolute", left: x - C + "px", top: y - C + "px", overflow: "visible", pointerEvents: "none", zIndex: "var(--z-overlay)", userSelect: "none", filter: "drop-shadow(0 1px 1px rgba(0,0,0,0.7))" }}>
      {els}
    </svg>
  );
}
