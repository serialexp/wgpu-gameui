import React from "react";
import { useFocusRing, ringStyle } from "../layout/focus.js";

// 13px true circle. Off = socket (well fill, inner shadow, lit rim — see --socket-* tokens).
// On = raised accent disc with a 1px plinth drop + dark pip. Not built on Key: a padding
// plinth under a circle clamps to a capsule and reads as an egg.
function Dot({ on, hover, ring }) {
  const k = hover ? "-hover" : "";
  const style = on ? {
    background: "linear-gradient(180deg, var(--accent-key" + k + "-top), var(--accent-key" + k + "-bottom))",
    border: "1px solid rgba(0,0,0,0.5)",
    boxShadow: "var(--accent-key-inset), 0 1px 0 var(--plinth)",
  } : {
    background: hover ? "var(--socket-fill-hover)" : "var(--socket-fill)",
    border: "1px solid var(--socket-border)",
    boxShadow: "var(--socket-inset), " + (hover ? "var(--socket-rim-hover)" : "var(--socket-rim)"),
  };
  return (
    <span style={{ flex: "none", width: "13px", height: "13px", borderRadius: "50%", boxSizing: "border-box", display: "flex", alignItems: "center", justifyContent: "center", ...style, ...ringStyle(ring) }}>
      {on ? <span style={{ width: "5px", height: "5px", borderRadius: "50%", background: "var(--ink-on-accent-key)", boxShadow: "0 1px 0 rgba(255,255,255,0.25)" }} /> : null}
    </span>
  );
}

// One Tab stop for the group (the selected option); arrows move and select, wrapping.
export function Radio({ options = [], value, onChange, direction = "column" }) {
  const [hov, setHov] = React.useState(null);
  const [ring, fp] = useFocusRing();
  const [fv, setFv] = React.useState(null);
  const refs = React.useRef({});
  const stop = options.some(o => o.value === value) ? value : options[0] && options[0].value;
  const key = (e, i) => {
    const d = e.key === "ArrowDown" || e.key === "ArrowRight" ? 1 : e.key === "ArrowUp" || e.key === "ArrowLeft" ? -1 : 0;
    if (e.key === " ") { e.preventDefault(); onChange && onChange(options[i].value); return; }
    if (!d) return;
    e.preventDefault();
    const n = options[(i + d + options.length) % options.length];
    onChange && onChange(n.value);
    refs.current[n.value] && refs.current[n.value].focus();
  };
  return (
    <div role="radiogroup" style={{ display: "flex", flexDirection: direction, gap: direction === "column" ? "max(0px, calc(var(--gap-section) - var(--hit-min)))" : "14px" }}>
      {options.map((o, i) => {
        const on = o.value === value;
        return (
          <span key={o.value} ref={el => { refs.current[o.value] = el; }} tabIndex={o.value === stop ? 0 : -1} role="radio" aria-checked={on}
            onFocus={e => { fp.onFocus(e); setFv(o.value); }} onBlur={fp.onBlur} onKeyDown={e => key(e, i)}
            onClick={() => onChange && onChange(o.value)} onMouseEnter={() => setHov(o.value)} onMouseLeave={() => setHov(null)}
            style={{ display: "inline-flex", alignItems: "center", gap: "8px", minHeight: "var(--hit-min)", minWidth: "var(--hit-min)", cursor: "pointer", userSelect: "none", outline: "none" }}>
            <Dot on={on} hover={hov === o.value} ring={ring && fv === o.value} />
            <span style={{ fontSize: "var(--text-body)", color: on ? "var(--ink-menu)" : "var(--ink-chip)" }}>{o.label}</span>
          </span>
        );
      })}
    </div>
  );
}
