import * as React from "react";
import { GraphPortType } from "./GraphPort";

export interface GraphPortData {
  id: string;
  label?: string;
  type: GraphPortType;
  /** Inline editor shown while the input is unwired (inputs only). Slider is 0–1. */
  field?: "number" | "slider" | "dropdown" | "checkbox" | "color";
  value?: any;
  options?: string[];
  step?: number;
  precision?: number;
  min?: number;
  max?: number;
  /** Standalone use only — NodeCanvas derives this from edges. */
  connected?: boolean;
}

export interface GraphNodeData {
  id: string;
  /** "reroute" = pass-through dot: needs only id/x/y; its type is inherited from what feeds it. */
  kind?: "node" | "reroute";
  title?: string;
  /** Header tint: --node-<category>. */
  category?: "input" | "texture" | "color" | "math" | "vector" | "shader" | "output" | "event" | "flow";
  x: number;
  y: number;
  /** Default 176. */
  width?: number;
  collapsed?: boolean;
  /** Right-aligned mono header readout. */
  meta?: string;
  inputs?: GraphPortData[];
  outputs?: GraphPortData[];
  /** Fills a sunken well between outputs and inputs. */
  preview?: React.ReactNode;
  /** Default 96. */
  previewHeight?: number;
}

/** Graph node: category-tinted header that collapses, output rows, optional preview, input rows with inline fields. */
export interface GraphNodeProps {
  node: GraphNodeData;
  /** From layoutNode(); computed if omitted. */
  layout?: any;
  /** Set of "in:<node>:<port>" / "out:<node>:<port>" keys (connectedPorts(edges)). */
  connected?: Set<string>;
  selected?: boolean;
  /** Last-picked node of the selection: brighter edge, glow, raised. */
  primary?: boolean;
  /** Being moved — deeper drop shadow. */
  lifted?: boolean;
  portState?: (side: "in" | "out", portId: string, type: GraphPortType) => "idle" | "hover" | "target" | "refused" | "dim";
  onMouseDown?: (e: React.MouseEvent) => void;
  onPortMouseDown?: (portId: string, side: "in" | "out", e: React.MouseEvent) => void;
  onToggleCollapse?: (collapsed: boolean) => void;
  onFieldChange?: (portId: string, value: any) => void;
  style?: React.CSSProperties;
}

export declare function GraphNode(props: GraphNodeProps): React.JSX.Element;
