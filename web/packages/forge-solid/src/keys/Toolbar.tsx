// Port of components/keys/Toolbar.jsx (Forge DS snapshot 1797569150-6948).
//
// A strip of latching tool keys sunk in a well. One tool is held at a time.

import { For, type JSX } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { renderGlyph } from "./Icon.tsx";
import { Key } from "./Key.tsx";

export interface ToolbarTool {
  id: string;
  glyph?: string;
  title?: string;
  separator?: boolean;
}

/** Latching tool strip sunk in a well; exactly one tool held. */
export interface ToolbarProps {
  tools: ToolbarTool[];
  value?: string;
  onChange?: (id: string) => void;
  vertical?: boolean;
  tone?: "default" | "latch";
}

export function Toolbar(props: ToolbarProps): JSX.Element {
  return (
    <div
      style={sx({
        display: "inline-flex",
        flexDirection: props.vertical ? "column" : "row",
        gap: "var(--gap-keys)",
        padding: "3px",
        borderRadius: "var(--radius-panel)",
        background: "var(--well)",
        border: "1px solid var(--well-border)",
        boxShadow: "inset 0 2px 4px rgba(0,0,0,0.55), 0 1px 0 rgba(255,255,255,0.06)",
      })}
    >
      <For each={props.tools ?? []}>
        {(t) =>
          t.separator ? (
            <span
              style={sx(
                props.vertical
                  ? { height: "1px", margin: "2px 3px", background: "var(--rule)", boxShadow: "var(--rule-hi)" }
                  : { width: "1px", margin: "3px 2px", background: "var(--rule)", boxShadow: "var(--rule-hi-v)" },
              )}
            />
          ) : (
            <Key
              tone={props.tone ?? "default"}
              hollow
              held={props.value === t.id}
              size={24}
              fontSize={12}
              title={t.title}
              onClick={() => props.onChange?.(t.id)}
            >
              {renderGlyph(t.glyph)}
            </Key>
          )
        }
      </For>
    </div>
  );
}
