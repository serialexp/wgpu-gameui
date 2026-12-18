// Port of components/mobile/SaveBar.jsx (Forge DS snapshot 1797569150-6948).
//
// Dirty-state footer for an edit pane. Absent while clean; when there are unsaved edits it docks to
// the pane's bottom edge with Revert and an accent Save. Save is never shown disabled on touch —
// the bar only exists when there is something to save.

import { type JSX, mergeProps, Show } from "solid-js";
import { StatusDot } from "../feedback/StatusDot.tsx";
import { sx } from "../foundation/sx.ts";
import { Key } from "../keys/Key.tsx";

/** Dirty-state footer (a.k.a. save bar, unsaved-changes bar) for a touch edit pane. Renders nothing while clean; docks Revert + accent Save to the pane bottom when dirty. */
export interface SaveBarProps {
  dirty?: boolean;
  /** Default "Unsaved changes". E.g. "3 changes to Claude · Fable". */
  message?: JSX.Element;
  onRevert?: () => void;
  onSave?: () => void;
  saving?: boolean;
  /** Home-indicator inset when the bar is the bottom of the screen. */
  safeBottom?: number;
}

const FACE = { height: "44px" };

export function SaveBar(rawProps: SaveBarProps): JSX.Element {
  const props = mergeProps(
    { dirty: false, message: "Unsaved changes" as JSX.Element, saving: false, safeBottom: 0 },
    rawProps,
  );
  return (
    <Show when={props.dirty}>
      <div
        role="region"
        aria-label="Unsaved changes"
        style={sx({
          flex: "none",
          display: "flex",
          alignItems: "center",
          gap: "10px",
          padding: `10px 12px ${10 + props.safeBottom}px 16px`,
          background: "var(--surface-status-opaque)",
          borderTop: "1px solid #040506",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.05), var(--cast-up)",
          position: "relative",
          zIndex: 2,
        })}
      >
        <StatusDot tone="waiting" size={7} pulse={false} />
        <span
          style={sx({
            flex: 1,
            minWidth: 0,
            fontSize: "14px",
            color: "var(--ink-row)",
            whiteSpace: "nowrap",
            overflow: "hidden",
            textOverflow: "ellipsis",
          })}
        >
          {props.message}
        </span>
        <Key onClick={props.onRevert && (() => props.onRevert?.())} faceStyle={FACE} pad="0 18px" fontSize={14}>
          Revert
        </Key>
        <Key
          tone="accent"
          onClick={props.onSave && (() => props.onSave?.())}
          disabled={props.saving}
          faceStyle={FACE}
          pad="0 18px"
          fontSize={14}
        >
          {props.saving ? "Saving…" : "Save"}
        </Key>
      </div>
    </Show>
  );
}
