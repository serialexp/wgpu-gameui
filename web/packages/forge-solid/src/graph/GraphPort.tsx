// Port of components/graph/GraphPort.jsx (Forge DS snapshot 1797569150-6948).
//
// Typed socket. Colour = data type (dot and wire share it). Filled = connected, hollow ring = open.
// exec ports are arrowheads (control flow), everything else a 9px dot. The 15px hit box carries
// data-port-id / data-node / data-side / data-type so a host can hit-test with elementFromPoint.
// States: idle · hover (grows + type-colour halo) · target (valid drop under a dragged wire) ·
// refused (incompatible drop — danger rim) · dim (not a legal target for the wire in hand).

import { createSignal, type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { portColor } from "./graphGeometry.ts";

export type GraphPortType =
  | "float"
  | "int"
  | "bool"
  | "vector"
  | "color"
  | "texture"
  | "shader"
  | "string"
  | "object"
  | "exec"
  | "any";

export type GraphPortState = "idle" | "hover" | "target" | "refused" | "dim";

/** Typed node socket: 9px dot (arrowhead for exec), filled when connected, hollow ring when open. */
export interface GraphPortProps {
  type?: GraphPortType;
  connected?: boolean;
  /** hover grows it; target = valid drop; refused = incompatible drop; dim = not a legal target for the wire in hand. */
  state?: GraphPortState;
  /** Written to data-node / data-port-id / data-side / data-type for elementFromPoint hit tests. */
  nodeId?: string;
  portId?: string;
  side?: "in" | "out";
  title?: string;
  /** Presence makes the port interactive (crosshair cursor, hover state). */
  onMouseDown?: (e: MouseEvent) => void;
  style?: SxStyle;
}

const ARROW = "polygon(0 0, 55% 0, 100% 50%, 55% 100%, 0 100%)";

export function GraphPort(rawProps: GraphPortProps): JSX.Element {
  const props = mergeProps({ type: "float" as GraphPortType, connected: false, state: "idle" as GraphPortState, side: "in" as const }, rawProps);
  const [h, setH] = createSignal(false);
  const st = () => (props.state === "idle" && h() && props.onMouseDown ? "hover" : props.state);
  const c = () => portColor(props.type);
  const big = () => st() === "hover" || st() === "target";
  const refused = () => st() === "refused";
  const rim = () => (refused() ? "var(--danger-text)" : c());
  const S = () => (big() ? 11 : 9);
  return (
    <span
      data-port-id={props.portId}
      data-node={props.nodeId}
      data-side={props.side}
      data-type={props.type}
      title={props.title}
      onMouseDown={(e) => props.onMouseDown?.(e)}
      onMouseEnter={() => setH(true)}
      onMouseLeave={() => setH(false)}
      style={sx(
        {
          width: "15px",
          height: "15px",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          cursor: props.onMouseDown ? "crosshair" : "default",
          opacity: st() === "dim" ? 0.3 : 1,
        },
        props.style,
      )}
    >
      <Show
        when={props.type === "exec"}
        fallback={
          <span
            style={sx({
              width: S(),
              height: S(),
              boxSizing: "border-box",
              borderRadius: "50%",
              background: props.connected ? c() : "var(--port-hollow)",
              border: props.connected
                ? refused()
                  ? "1.5px solid var(--danger-text)"
                  : "1px solid rgba(0,0,0,0.7)"
                : `2px solid ${rim()}`,
              boxShadow: big()
                ? `0 0 0 3px color-mix(in oklab, ${c()} 30%, transparent)`
                : refused()
                  ? "0 0 0 3px var(--danger-ring)"
                  : "0 1px 2px rgba(0,0,0,0.6)",
            })}
          />
        }
      >
        <span
          style={sx({
            position: "relative",
            width: S(),
            height: S() + 1,
            clipPath: ARROW,
            background: rim(),
            filter: big() ? "brightness(1.15)" : undefined,
          })}
        >
          <Show when={!props.connected}>
            <span style={sx({ position: "absolute", inset: "2px", clipPath: ARROW, background: "var(--port-hollow)" })} />
          </Show>
        </span>
      </Show>
    </span>
  );
}
