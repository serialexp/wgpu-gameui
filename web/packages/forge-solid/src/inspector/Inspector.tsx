// Port of components/inspector/Inspector.jsx (Forge DS snapshot 1797569150-6948).
//
// The one named assembly: dock header · identity · grouped properties · one commit footer.
// selection: "single" | "multi" | "none". Apply/Revert gate on dirty; Delete is the only danger key.

import { type JSX, mergeProps, Show } from "solid-js";
import { Badge } from "../feedback/Badge.tsx";
import { sx } from "../foundation/sx.ts";
import { Icon } from "../keys/Icon.tsx";
import { Key } from "../keys/Key.tsx";

/** The named property-panel assembly: identity, grouped properties, one commit footer. */
export interface InspectorProps {
  tab?: string;
  selection?: "single" | "multi" | "none";
  name?: string;
  path?: string;
  count?: number;
  dirty?: boolean;
  onApply?: () => void;
  onRevert?: () => void;
  onDelete?: () => void;
  onClose?: () => void;
  children?: JSX.Element;
  maxBodyHeight?: number;
}

export function Inspector(rawProps: InspectorProps): JSX.Element {
  const props = mergeProps(
    { tab: "Inspector", selection: "single" as const, count: 3, dirty: false, maxBodyHeight: 452 },
    rawProps,
  );
  const none = () => props.selection === "none";
  const multi = () => props.selection === "multi";
  return (
    <div
      style={sx({
        width: "var(--inspector-w)",
        display: "flex",
        flexDirection: "column",
        borderRadius: "var(--radius-panel)",
        overflow: "hidden",
        background: "var(--surface-dock-opaque)",
        border: "1px solid var(--rule)",
        boxShadow: "var(--shadow-inspector)",
        fontFamily: "var(--font-sans)",
      })}
    >
      <div
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: "1px",
          height: "var(--h-dock-header)",
          padding: "0 3px",
          boxSizing: "border-box",
          background: "var(--surface-dock-header-opaque)",
          borderBottom: "1px solid #0a0b0d",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.09)",
        })}
      >
        <Key held hollow pad="2px 7px" fontSize={11}>
          {props.tab}
        </Key>
        <span style={sx({ marginLeft: "auto", display: "flex", gap: "1px" })}>
          <Key tone="ghost" size={17} pad="0" title="Pin">
            <Icon name="push-pin" size="var(--icon-key-sm)" />
          </Key>
          <Key tone="ghost" size={17} pad="0" title="Close" onClick={props.onClose && (() => props.onClose?.())}>
            <Icon name="x" weight="bold" size={10} />
          </Key>
        </span>
      </div>
      <Show
        when={!none()}
        fallback={
          <div
            style={sx({
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              justifyContent: "center",
              gap: "7px",
              padding: "46px 20px",
              textAlign: "center",
            })}
          >
            <span style={sx({ display: "flex", color: "var(--ink-empty)" })}>
              <Icon name="cursor-click" size="var(--icon-empty)" />
            </span>
            <span style={sx({ fontSize: "var(--text-menu)", color: "var(--ink-caption)" })}>Nothing selected</span>
            <span
              style={sx({ fontSize: "var(--text-dense)", lineHeight: 1.5, color: "var(--ink-disabled)", textWrap: "pretty" })}
            >
              Select an object in the viewport or outliner to edit its properties.
            </span>
          </div>
        }
      >
        <div
          style={sx({
            display: "flex",
            flexDirection: "column",
            gap: "12px",
            padding: "11px",
            maxHeight: `${props.maxBodyHeight}px`,
            overflowY: "auto",
            scrollbarWidth: "none",
          })}
        >
          <div style={sx({ display: "flex", flexDirection: "column", gap: "5px" })}>
            <div style={sx({ display: "flex", alignItems: "center", gap: "6px" })}>
              <Badge tone="live">{multi() ? `${props.count} objects` : "live"}</Badge>
              {props.dirty ? <Badge tone="stale">Edited</Badge> : null}
            </div>
            <span
              style={sx({
                display: "flex",
                alignItems: "center",
                height: "23px",
                padding: "0 7px",
                boxSizing: "border-box",
                borderRadius: "var(--radius)",
                background: "var(--well)",
                border: "1px solid var(--well-border)",
                boxShadow: "var(--well-inset-row)",
                fontSize: "var(--text-menu)",
                color: multi() ? "var(--ink-disabled)" : "var(--ink-value)",
                opacity: multi() ? 0.5 : 1,
              })}
            >
              {multi() ? "—" : props.name}
            </span>
            {props.path && !multi() ? (
              <span style={sx({ fontFamily: "var(--font-mono)", fontSize: "9px", color: "var(--ink-dim)" })}>
                {props.path}
              </span>
            ) : null}
          </div>
          {props.children}
        </div>
      </Show>
      <div
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: "5px",
          padding: "8px 10px",
          background: "var(--surface-status-opaque)",
          borderTop: "1px solid var(--rule)",
        })}
      >
        <Key tone="accent" disabled={!props.dirty || none()} pad="4px 10px" onClick={props.onApply && (() => props.onApply?.())}>
          Apply
        </Key>
        <Key tone="ghost" disabled={!props.dirty || none()} pad="4px 9px" onClick={props.onRevert && (() => props.onRevert?.())}>
          Revert
        </Key>
        <span style={sx({ marginLeft: "auto" })}>
          <Key tone="danger" disabled={none()} pad="4px 9px" onClick={props.onDelete && (() => props.onDelete?.())}>
            Delete
          </Key>
        </span>
      </div>
    </div>
  );
}
