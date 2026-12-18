import * as React from "react";

export type GraphPortType = "float" | "int" | "bool" | "vector" | "color" | "texture" | "shader" | "string" | "object" | "exec" | "any";

/** Typed node socket: 9px dot (arrowhead for exec), filled when connected, hollow ring when open. */
export interface GraphPortProps {
  type?: GraphPortType;
  connected?: boolean;
  /** hover grows it; target = valid drop; refused = incompatible drop; dim = not a legal target for the wire in hand. */
  state?: "idle" | "hover" | "target" | "refused" | "dim";
  /** Written to data-node / data-port-id / data-side / data-type for elementFromPoint hit tests. */
  nodeId?: string;
  portId?: string;
  side?: "in" | "out";
  title?: string;
  /** Presence makes the port interactive (crosshair cursor, hover state). */
  onMouseDown?: (e: React.MouseEvent) => void;
  style?: React.CSSProperties;
}

export declare function GraphPort(props: GraphPortProps): React.JSX.Element;
