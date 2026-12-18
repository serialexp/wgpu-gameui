import React from "react";
import { Icon } from "../keys/Icon.jsx";
import { Key } from "../keys/Key.jsx";
import { Badge } from "../feedback/Badge.jsx";

// The one named assembly: dock header · identity · grouped properties · one commit footer.
// selection: "single" | "multi" | "none". Apply/Revert gate on dirty; Delete is the only danger key.
export function Inspector({ tab = "Inspector", selection = "single", name, path, count = 3, dirty = false, onApply, onRevert, onDelete, onClose, children, maxBodyHeight = 452 }) {
  const none = selection === "none", multi = selection === "multi";
  return (
    <div style={{ width: "var(--inspector-w)", display: "flex", flexDirection: "column", borderRadius: "var(--radius-panel)", overflow: "hidden", background: "var(--surface-dock-opaque)",
      border: "1px solid var(--rule)", boxShadow: "var(--shadow-inspector)", fontFamily: "var(--font-sans)" }}>
      <div style={{ display: "flex", alignItems: "center", gap: "1px", height: "var(--h-dock-header)", padding: "0 3px", boxSizing: "border-box", background: "var(--surface-dock-header-opaque)",
        borderBottom: "1px solid #0a0b0d", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.09)" }}>
        <Key held hollow pad="2px 7px" fontSize={11}>{tab}</Key>
        <span style={{ marginLeft: "auto", display: "flex", gap: "1px" }}>
          <Key tone="ghost" size={17} pad="0" title="Pin"><Icon name="push-pin" size="var(--icon-key-sm)" /></Key>
          <Key tone="ghost" size={17} pad="0" title="Close" onClick={onClose}><Icon name="x" weight="bold" size={10} /></Key>
        </span>
      </div>
      {none ? (
        <div style={{ display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: "7px", padding: "46px 20px", textAlign: "center" }}>
          <span style={{ display: "flex", color: "var(--ink-empty)" }}><Icon name="cursor-click" size="var(--icon-empty)" /></span>
          <span style={{ fontSize: "var(--text-menu)", color: "var(--ink-caption)" }}>Nothing selected</span>
          <span style={{ fontSize: "var(--text-dense)", lineHeight: 1.5, color: "var(--ink-disabled)", textWrap: "pretty" }}>Select an object in the viewport or outliner to edit its properties.</span>
        </div>
      ) : (
        <div style={{ display: "flex", flexDirection: "column", gap: "12px", padding: "11px", maxHeight: maxBodyHeight + "px", overflowY: "auto", scrollbarWidth: "none" }}>
          <div style={{ display: "flex", flexDirection: "column", gap: "5px" }}>
            <div style={{ display: "flex", alignItems: "center", gap: "6px" }}>
              <Badge tone="live">{multi ? count + " objects" : "live"}</Badge>
              {dirty ? <Badge tone="stale">Edited</Badge> : null}
            </div>
            <span style={{ display: "flex", alignItems: "center", height: "23px", padding: "0 7px", boxSizing: "border-box", borderRadius: "var(--radius)", background: "var(--well)", border: "1px solid var(--well-border)",
              boxShadow: "var(--well-inset-row)", fontSize: "var(--text-menu)", color: multi ? "var(--ink-disabled)" : "var(--ink-value)", opacity: multi ? 0.5 : 1 }}>{multi ? "—" : name}</span>
            {path && !multi ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", color: "var(--ink-dim)" }}>{path}</span> : null}
          </div>
          {children}
        </div>
      )}
      <div style={{ display: "flex", alignItems: "center", gap: "5px", padding: "8px 10px", background: "var(--surface-status-opaque)", borderTop: "1px solid var(--rule)" }}>
        <Key tone="accent" disabled={!dirty || none} pad="4px 10px" onClick={onApply}>Apply</Key>
        <Key tone="ghost" disabled={!dirty || none} pad="4px 9px" onClick={onRevert}>Revert</Key>
        <span style={{ marginLeft: "auto" }}><Key tone="danger" disabled={none} pad="4px 9px" onClick={onDelete}>Delete</Key></span>
      </div>
    </div>
  );
}
