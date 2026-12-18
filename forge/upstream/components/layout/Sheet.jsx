import React from "react";
import { StatusIcon } from "../feedback/StatusIcon.jsx";

// Static raised surface: title + description header, free body, status-gradient footer.
// Lives in page flow — no backdrop, no focus trap, no drag. Modal is Sheet + backdrop + trap.
// onSubmit: Enter in a single-line input calls it (the primary action's handler).
export function Sheet({ title, description, children, actions, meta, width = 340, tone, icon, center = false, align = "center", onSubmit,
  surfaceRef, role, labelId, onKeyDown, onMouseDown, surfaceProps }) {
  const own = React.useRef("fs-" + Math.random().toString(36).slice(2, 8)).current;
  const id = labelId || own;
  const mark = icon || (tone ? <StatusIcon tone={tone} /> : null);
  const key = e => {
    if (onKeyDown) onKeyDown(e);
    if (e.defaultPrevented || !onSubmit || e.key !== "Enter" || e.shiftKey || e.altKey) return;
    const t = e.target;
    if (t.tagName === "INPUT" && !/^(checkbox|radio|button|submit)$/.test(t.type)) { e.preventDefault(); onSubmit(); }
  };
  const surface = (
    <div ref={surfaceRef} role={role || (onSubmit ? "form" : "region")} aria-labelledby={title != null ? id + "-t" : undefined} tabIndex={-1} onKeyDown={key} onMouseDown={onMouseDown} {...surfaceProps}
      style={{ width: typeof width === "number" ? width + "px" : width, maxWidth: "100%", display: "flex", flexDirection: "column", borderRadius: "var(--radius-panel)", background: "var(--surface-dialog)", outline: "none",
        backdropFilter: "blur(18px)", border: "1px solid var(--edge-sheet)", boxShadow: "var(--shadow-sheet)" }}>
      {title != null || description != null ? (
        <div style={{ display: "flex", gap: "11px", padding: "12px 14px 12px" }}>
          {mark ? <span style={{ flex: "none", paddingTop: "1px" }}>{mark}</span> : null}
          <div style={{ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: "6px" }}>
            {title != null ? <div id={id + "-t"} style={{ fontSize: "12.5px", fontWeight: 600, color: "var(--ink-value)" }}>{title}</div> : null}
            {description != null ? <div style={{ fontSize: "11.5px", lineHeight: 1.55, color: "var(--ink-glyph)", textWrap: "pretty" }}>{description}</div> : null}
          </div>
        </div>
      ) : null}
      {children != null ? <div style={{ display: "flex", flexDirection: "column", gap: "10px", padding: title != null || description != null ? "0 14px 14px" : "14px" }}>{children}</div> : null}
      {actions || meta ? (
        <div style={{ display: "flex", gap: "6px", alignItems: "center", padding: "9px 12px", background: "var(--surface-status-opaque)", borderTop: "1px solid var(--rule)" }}>
          {meta ? <div style={{ flex: 1, minWidth: 0, fontSize: "11px", color: "var(--ink-muted)", display: "flex", alignItems: "center", gap: "6px" }}>{meta}</div> : <div style={{ flex: 1 }} />}
          {actions}
        </div>
      ) : null}
    </div>
  );
  if (!center) return surface;
  return <div style={{ width: "100%", height: "100%", minHeight: 0, boxSizing: "border-box", padding: "24px 12px", overflow: "auto", display: "flex", justifyContent: "center", alignItems: align === "start" ? "flex-start" : "center" }}>{surface}</div>;
}
