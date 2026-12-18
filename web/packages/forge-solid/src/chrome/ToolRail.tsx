// Port of components/chrome/ToolRail.jsx (Forge DS snapshot 1797569150-6948).
//
// Docked tool rail: a chrome band on the viewport's edge (not a well). Tools latch to accent;
// toggle items latch independently. Tooltip opens outward, away from the docked edge.
// Drag the grip to re-dock: the nearest edge of the parent (by X-shaped diagonal zones) wins, live.

import { createSignal, For, type JSX, mergeProps, onCleanup } from "solid-js";
import { Tooltip, type TooltipSide } from "../feedback/Tooltip.tsx";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";
import { Key } from "../keys/Key.tsx";

export type RailEdge = "left" | "right" | "top" | "bottom";

export interface RailTool {
  id: string;
  glyph?: string;
  label?: string;
  shortcut?: string;
  /** Latches independently of `value` (e.g. snap). */
  toggle?: boolean;
  disabled?: boolean;
  separator?: boolean;
}

/** Docked tool rail on a viewport edge: latching tools + independent toggles, outward tooltips with shortcuts. */
export interface ToolRailProps {
  tools: RailTool[];
  value?: string;
  onChange?: (id: string) => void;
  toggles?: Record<string, boolean>;
  onToggle?: (id: string, on: boolean) => void;
  /** Which edge of the viewport the rail is docked to. Default "left". */
  edge?: RailEdge;
  /** Enables grip drag-to-dock; called live with the nearest edge of the rail's parent. */
  onEdgeChange?: (edge: RailEdge) => void;
  grip?: boolean;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
}

const OUT: Record<RailEdge, TooltipSide> = { left: "right", right: "left", top: "bottom", bottom: "top" };
const FLOW = { left: "row", right: "row-reverse", top: "column", bottom: "column-reverse" } as const;

/** flex-direction for the rail's parent so the rail sits on `edge` when rendered first. */
export function dockFlow(edge: RailEdge): "row" | "row-reverse" | "column" | "column-reverse" {
  return FLOW[edge] || "row";
}

/** The edge of `rect` nearest the point, by the X-shaped diagonal zones (upstream's grip rule). */
export function nearestEdge(
  rect: { left: number; top: number; width: number; height: number },
  x: number,
  y: number,
): RailEdge {
  const fx = (x - rect.left) / rect.width;
  const fy = (y - rect.top) / rect.height;
  const d: Record<RailEdge, number> = { left: fx, right: 1 - fx, top: fy, bottom: 1 - fy };
  return (Object.keys(d) as RailEdge[]).reduce((a, b) => (d[a] <= d[b] ? a : b));
}

const BORDER_SIDE: Record<RailEdge, string> = {
  left: "borderRight",
  right: "borderLeft",
  top: "borderBottom",
  bottom: "borderTop",
};
const CAST: Record<RailEdge, string> = { left: "2px 0 8px", right: "-2px 0 8px", top: "0 2px 8px", bottom: "0 -2px 8px" };
const LIP: Record<RailEdge, string> = {
  left: "inset -1px 0 0",
  right: "inset 1px 0 0",
  top: "inset 0 -1px 0",
  bottom: "inset 0 1px 0",
};

export function ToolRail(rawProps: ToolRailProps): JSX.Element {
  const props = mergeProps(
    { tools: [] as RailTool[], toggles: {} as Record<string, boolean>, edge: "left" as RailEdge, grip: true },
    rawProps,
  );
  let rail: HTMLDivElement | undefined;
  const [dragging, setDragging] = createSignal(false);
  let stop: (() => void) | null = null;
  onCleanup(() => stop?.());
  const onGripDown = (e: PointerEvent) => {
    if (!props.onEdgeChange || e.button !== 0) return;
    e.preventDefault();
    const host = rail?.parentElement;
    if (!host) return;
    setDragging(true);
    let cur = props.edge;
    const move = (ev: PointerEvent) => {
      const next = nearestEdge(host.getBoundingClientRect(), ev.clientX, ev.clientY);
      if (next !== cur) {
        cur = next;
        props.onEdgeChange?.(next);
      }
    };
    const up = () => stop?.();
    stop = () => {
      setDragging(false);
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      stop = null;
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };
  const vertical = () => props.edge === "left" || props.edge === "right";
  return (
    <div
      ref={rail}
      role="toolbar"
      aria-orientation={vertical() ? "vertical" : "horizontal"}
      style={sx(
        {
          position: "relative",
          display: "flex",
          flexDirection: vertical() ? "column" : "row",
          alignItems: "center",
          gap: "2px",
          padding: "3px",
          flexShrink: 0,
          boxSizing: "border-box",
          zIndex: 20,
          background: vertical() ? "var(--surface-toolbar-v)" : "var(--surface-toolbar)",
          [BORDER_SIDE[props.edge]]: "1px solid rgba(0,0,0,0.7)",
          boxShadow: `${LIP[props.edge]} rgba(255,255,255,0.05), ${CAST[props.edge]} rgba(0,0,0,0.35)${dragging() ? ", inset 0 0 0 1px var(--accent-glow)" : ""}`,
        },
        props.style,
      )}
    >
      {props.grip ? (
        <span
          onPointerDown={onGripDown}
          title={props.onEdgeChange ? "Drag to dock" : undefined}
          style={sx({
            display: "block",
            cursor: props.onEdgeChange ? (dragging() ? "grabbing" : "grab") : "default",
            padding: vertical() ? "3px 4px" : "4px 3px",
            backgroundClip: "content-box",
            touchAction: "none",
            flexShrink: 0,
            borderRadius: "1px",
            boxShadow: vertical() ? "0 1px 0 rgba(0,0,0,0.5)" : "1px 0 0 rgba(0,0,0,0.5)",
            width: vertical() ? "14px" : "3px",
            height: vertical() ? "3px" : "14px",
            margin: vertical() ? "2px 0 4px" : "0 4px 0 2px",
            background: `repeating-linear-gradient(${vertical() ? "90deg" : "180deg"}, ${dragging() ? "var(--accent-grip)" : "rgba(255,255,255,0.28)"} 0 1px, transparent 1px 3px)`,
          })}
        />
      ) : null}
      <For each={props.tools}>
        {(t) =>
          t.separator ? (
            <span
              style={sx(
                vertical()
                  ? { alignSelf: "stretch", height: "1px", margin: "3px 3px", background: "var(--rule)", boxShadow: "var(--rule-hi)" }
                  : { alignSelf: "stretch", width: "1px", margin: "3px 3px", background: "var(--rule)", boxShadow: "var(--rule-hi-v)" },
              )}
            />
          ) : (
            <Tooltip label={t.label || t.id} shortcut={t.shortcut} side={OUT[props.edge]}>
              <Key
                tone="latch"
                hollow
                size={24}
                fontSize={12}
                disabled={t.disabled}
                held={t.toggle ? !!props.toggles[t.id] : props.value === t.id}
                onClick={() => (t.toggle ? props.onToggle?.(t.id, !props.toggles[t.id]) : props.onChange?.(t.id))}
              >
                {renderGlyph(t.glyph)}
              </Key>
            </Tooltip>
          )
        }
      </For>
    </div>
  );
}
