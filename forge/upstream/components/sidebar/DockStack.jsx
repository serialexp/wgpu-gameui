import React from "react";
import { Splitter } from "../layout/Splitter.jsx";

// Vertical stack of DockSections filling a dock. Expanded sections share the height by weight;
// a horizontal Splitter sits between adjacent expanded sections. Collapsed sections shrink to
// their header, and the rest take the space. `fixed` sections size to content.
export function DockStack({ children, style }) {
  const items = React.Children.toArray(children).filter(Boolean);
  const wrap = React.useRef([]);
  const [w, setW] = React.useState(() => items.map(c => c.props.weight != null ? c.props.weight : 1));
  const [col, setCol] = React.useState(() => items.map(c => !!c.props.defaultCollapsed));
  const grows = i => !col[i] && !items[i].props.fixed;
  const drag = i => e => {
    const a = wrap.current[i - 1], b = wrap.current[i];
    if (!a || !b) return;
    const ra = a.getBoundingClientRect(), rb = b.getBoundingClientRect();
    const minA = 22 + (items[i - 1].props.minHeight != null ? items[i - 1].props.minHeight : 66);
    const minB = 22 + (items[i].props.minHeight != null ? items[i].props.minHeight : 66);
    const total = ra.height + rb.height;
    const na = Math.min(total - minB, Math.max(minA, e.clientY - ra.top - 3));
    setW(prev => prev.map((v, k) => {
      if (k === i - 1) return na;
      if (k === i) return total - na;
      const el = wrap.current[k];
      return grows(k) && el ? el.getBoundingClientRect().height : v;
    }));
  };
  const out = [];
  items.forEach((c, i) => {
    if (i > 0 && grows(i - 1) && grows(i)) out.push(<Splitter key={"s" + i} orientation="horizontal" onDrag={drag(i)} />);
    out.push(
      <div key={c.key || i} ref={el => (wrap.current[i] = el)}
        style={{ flex: grows(i) ? w[i] + " 1 0px" : "none", minHeight: grows(i) ? 22 + (c.props.minHeight != null ? c.props.minHeight : 66) + "px" : undefined, display: "flex", flexDirection: "column" }}>
        {React.cloneElement(c, { collapsed: col[i], first: i === 0, onToggle: () => setCol(p => p.map((v, k) => k === i ? !v : v)) })}
      </div>
    );
  });
  return <div style={{ display: "flex", flexDirection: "column", height: "100%", minHeight: 0, ...style }}>{out}</div>;
}
