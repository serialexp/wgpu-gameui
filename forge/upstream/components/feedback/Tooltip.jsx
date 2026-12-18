import React from "react";

// No delay. 7px offset on the outward side. Shortcut hint in #8d959d (one step over the menu value).
export function Tooltip({ label, shortcut, side = "top", pinned = false, children }) {
  const [show, setShow] = React.useState(false);
  const pos = side === "bottom" ? { top: "calc(100% + 7px)", left: "50%", transform: "translateX(-50%)" }
    : side === "right" ? { left: "calc(100% + 7px)", top: "50%", transform: "translateY(-50%)" }
    : side === "left" ? { right: "calc(100% + 7px)", top: "50%", transform: "translateY(-50%)" }
    : { bottom: "calc(100% + 7px)", left: "50%", transform: "translateX(-50%)" };
  return (
    <span style={{ position: "relative", display: "inline-block" }} onMouseEnter={() => setShow(true)} onMouseLeave={() => setShow(false)}>
      {children}
      {show || pinned ? (
        <span style={{ position: "absolute", ...pos, zIndex: "var(--z-tooltip)", whiteSpace: "nowrap", padding: "4px 7px", borderRadius: "var(--radius)",
          background: "var(--surface-tooltip)", backdropFilter: "var(--blur-tooltip)", border: "1px solid rgba(0,0,0,0.7)", boxShadow: "var(--shadow-tooltip)", fontSize: "11px", color: "var(--ink-emph)", pointerEvents: "none" }}>
          {label}{shortcut ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--ink-tip-hint)", marginLeft: "5px" }}>{shortcut}</span> : null}
        </span>
      ) : null}
    </span>
  );
}
