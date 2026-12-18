import React from "react";

// Proportional grid of cells (waffle chart). Each cell = total / cells units; segments are
// allotted by largest remainder so cell counts always sum exactly. Unfilled cells are sockets.
// Hovering a cell or legend row lights that segment everywhere; others dim.
function allot(segs, total, cells) {
  const raw = segs.map(s => (s.value / (total || 1)) * cells);
  const n = raw.map(Math.floor);
  let left = Math.min(cells, Math.round(segs.reduce((a, s) => a + s.value, 0) / (total || 1) * cells)) - n.reduce((a, b) => a + b, 0);
  raw.map((r, i) => [r - n[i], i]).sort((a, b) => b[0] - a[0]).forEach(([, i]) => { if (left > 0) { n[i]++; left--; } });
  return n;
}

export function Waffle({ segments = [], total, cells = 100, columns = 10, cell = 12, gap = 2, legend = true, format, hovered, onHover }) {
  const [own, setOwn] = React.useState(null);
  const hot = hovered !== undefined ? hovered : own;
  const set = id => { setOwn(id); onHover && onHover(id); };
  const sum = segments.reduce((a, s) => a + s.value, 0);
  const tot = total != null ? total : sum;
  const counts = allot(segments, tot, cells);
  const map = []; segments.forEach((s, i) => { for (let k = 0; k < counts[i]; k++) map.push(s); });
  const fmt = format || (v => String(v));
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "10px" }}>
      <div onMouseLeave={() => set(null)} style={{ display: "grid", gridTemplateColumns: `repeat(${columns}, ${cell}px)`, gap: gap + "px", alignSelf: "flex-start" }}>
        {Array.from({ length: cells }, (_, i) => {
          const s = map[i];
          const dim = hot != null && (!s || s.id !== hot);
          return <span key={i} onMouseEnter={() => set(s ? s.id : null)} title={s ? s.label : undefined}
            style={{ width: cell + "px", height: cell + "px", boxSizing: "border-box", borderRadius: "2px", transition: "opacity 120ms ease-out", opacity: dim ? 0.3 : 1,
              ...(s ? { background: s.color, border: "1px solid rgba(0,0,0,0.55)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.3)" }
                    : { background: "var(--socket-fill)", border: "1px solid var(--socket-border)", boxShadow: "var(--socket-inset)" }) }} />;
        })}
      </div>
      {legend ? (
        <div onMouseLeave={() => set(null)} style={{ display: "flex", flexDirection: "column" }}>
          {segments.map(s => {
            const on = hot === s.id;
            return (
              <div key={s.id} onMouseEnter={() => set(s.id)} style={{ display: "flex", alignItems: "center", gap: "7px", height: "20px", padding: "0 6px", borderRadius: "var(--radius)", background: on ? "var(--row-hover)" : "transparent", opacity: hot != null && !on ? 0.55 : 1 }}>
                <span style={{ width: "8px", height: "8px", flex: "none", borderRadius: "2px", background: s.color, border: "1px solid rgba(0,0,0,0.55)" }} />
                <span style={{ flex: 1, minWidth: 0, fontSize: "var(--text-menu)", color: on ? "var(--ink-value)" : "var(--ink-title)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{s.label}</span>
                <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-caption)" }}>{fmt(s.value)}</span>
                <span style={{ width: "34px", textAlign: "right", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-dim)" }}>{Math.round((s.value / (tot || 1)) * 100)}%</span>
              </div>
            );
          })}
          {tot > sum ? (
            <div style={{ display: "flex", alignItems: "center", gap: "7px", height: "20px", padding: "0 6px" }}>
              <span style={{ width: "8px", height: "8px", flex: "none", boxSizing: "border-box", borderRadius: "2px", background: "var(--socket-fill)", border: "1px solid var(--socket-border)" }} />
              <span style={{ flex: 1, fontSize: "var(--text-menu)", color: "var(--ink-dim)" }}>Free</span>
              <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-dim)" }}>{fmt(tot - sum)}</span>
              <span style={{ width: "34px", textAlign: "right", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-dim)" }}>{Math.round(((tot - sum) / (tot || 1)) * 100)}%</span>
            </div>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}
