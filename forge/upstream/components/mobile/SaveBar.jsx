import React from "react";
import { Key } from "../keys/Key.jsx";
import { StatusDot } from "../feedback/StatusDot.jsx";

// Dirty-state footer for an edit pane. Absent while clean; when there are unsaved edits it docks to
// the pane's bottom edge with Revert and an accent Save. Save is never shown disabled on touch —
// the bar only exists when there is something to save.
export function SaveBar({ dirty = false, message = "Unsaved changes", onRevert, onSave, saving = false, safeBottom = 0 }) {
  if (!dirty) return null;
  const h = { faceStyle: { height: "44px" }, pad: "0 18px", fontSize: 14 };
  return (
    <div role="region" aria-label="Unsaved changes" style={{ flex: "none", display: "flex", alignItems: "center", gap: "10px", padding: "10px 12px " + (10 + safeBottom) + "px 16px",
      background: "var(--surface-status-opaque)", borderTop: "1px solid #040506", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.05), var(--cast-up)", position: "relative", zIndex: 2 }}>
      <StatusDot tone="waiting" size={7} pulse={false} />
      <span style={{ flex: 1, minWidth: 0, fontSize: "14px", color: "var(--ink-row)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{message}</span>
      <Key onClick={onRevert} {...h}>Revert</Key>
      <Key tone="accent" onClick={onSave} disabled={saving} {...h}>{saving ? "Saving…" : "Save"}</Key>
    </div>
  );
}
