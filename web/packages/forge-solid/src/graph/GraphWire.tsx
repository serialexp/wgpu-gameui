// Port of components/graph/GraphWire.jsx (Forge DS snapshot 1797569150-6948).
//
// One connection, drawn as an SVG <g> — render inside an <svg>. Horizontal-tangent bezier,
// out-port (left) to in-port (right). Stroke = source type colour; an implicit conversion
// (toType ≠ type) fades to the target colour. A dark under-stroke keeps wires legible over grid and nodes.
// States: idle · hot (hovered, or an end node is selected) · selected (accent halo) · draft (dashed, in hand) ·
// refused (dashed danger — over an incompatible port) · dim. NodeCanvas inserts a reroute on double-click.
//
// Deviation: the double-click prop is `onDblClick`, Solid's spelling of upstream's `onDoubleClick`.

import { createMemo, createSignal, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { portColor, wirePath } from "./graphGeometry.ts";
import type { GraphPortType } from "./GraphPort.tsx";

export type GraphWireState = "idle" | "hot" | "selected" | "draft" | "refused" | "dim";

/** One connection as an SVG <g> (render inside <svg>): horizontal-tangent bezier, out-port → in-port, coloured by type. */
export interface GraphWireProps {
  /** Unique — used for the conversion gradient id. */
  id?: string;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  /** Source port type — sets the stroke colour. */
  type?: GraphPortType;
  /** Target port type; when different the wire fades from type to toType (implicit conversion). */
  toType?: GraphPortType | null;
  /** hot = hovered or an end node selected; draft = dashed, in hand; refused = dashed danger. */
  state?: GraphWireState;
  /** Adds a 12px invisible hit stroke with hover. */
  onMouseDown?: (e: MouseEvent) => void;
  /** NodeCanvas uses this to insert a reroute. Upstream's `onDoubleClick`, in Solid's spelling. */
  onDblClick?: (e: MouseEvent) => void;
}

export function GraphWire(rawProps: GraphWireProps): JSX.Element {
  const props = mergeProps({ id: "w", type: "float" as GraphPortType, state: "idle" as GraphWireState }, rawProps);
  const [h, setH] = createSignal(false);
  const st = () => (props.state === "idle" && h() ? "hot" : props.state);
  // A memo, so a wire whose ends didn't move writes no `d` when its neighbours' do.
  const d = createMemo(() => wirePath(props.x1, props.y1, props.x2, props.y2));
  const a = () => portColor(props.type);
  const b = () => portColor(props.toType || props.type);
  const grad = () => !!props.toType && props.toType !== props.type && st() !== "refused";
  const gid = () => `gw-${String(props.id).replace(/[^\w-]/g, "")}`;
  const w = () => (props.type === "exec" ? 2.5 : 2) + (st() === "hot" || st() === "selected" ? 0.75 : 0);
  const dash = () => (st() === "draft" || st() === "refused" ? "6 4" : undefined);
  return (
    <g style={{ opacity: st() === "dim" ? 0.3 : st() === "idle" ? 0.82 : 1 }}>
      <Show when={grad()}>
        <defs>
          <linearGradient id={gid()} gradientUnits="userSpaceOnUse" x1={props.x1} y1={props.y1} x2={props.x2} y2={props.y2}>
            <stop offset="0" style={{ "stop-color": a() }} />
            <stop offset="1" style={{ "stop-color": b() }} />
          </linearGradient>
        </defs>
      </Show>
      <Show when={st() === "selected"}>
        <path
          d={d()}
          style={sx({ fill: "none", stroke: "var(--accent)", strokeWidth: w() + 5, strokeOpacity: 0.35, strokeLinecap: "round" })}
        />
      </Show>
      <path
        d={d()}
        style={sx({
          fill: "none",
          stroke: "var(--wire-shadow)",
          strokeWidth: w() + 2.5,
          strokeLinecap: "round",
          strokeDasharray: dash(),
        })}
      />
      <path
        data-wire={props.id}
        d={d()}
        style={sx({
          fill: "none",
          stroke: st() === "refused" ? "var(--danger-text)" : grad() ? `url(#${gid()})` : a(),
          strokeWidth: w(),
          strokeLinecap: "round",
          strokeDasharray: dash(),
        })}
      />
      <Show when={props.onMouseDown}>
        <path
          d={d()}
          onMouseDown={(e) => props.onMouseDown?.(e)}
          onDblClick={(e) => props.onDblClick?.(e)}
          onMouseEnter={() => setH(true)}
          onMouseLeave={() => setH(false)}
          style={sx({ fill: "none", stroke: "transparent", strokeWidth: 12, pointerEvents: "stroke", cursor: "pointer" })}
        />
      </Show>
    </g>
  );
}
