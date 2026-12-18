import * as React from "react";
import { GraphPortType } from "./GraphPort";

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
  state?: "idle" | "hot" | "selected" | "draft" | "refused" | "dim";
  /** Adds a 12px invisible hit stroke with hover. */
  onMouseDown?: (e: React.MouseEvent) => void;
  /** NodeCanvas uses this to insert a reroute. */
  onDoubleClick?: (e: React.MouseEvent) => void;
}

export declare function GraphWire(props: GraphWireProps): React.JSX.Element;
