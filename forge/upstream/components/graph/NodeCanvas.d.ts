import * as React from "react";
import { GraphNodeData } from "./GraphNode";
import { GraphNodeTemplate } from "./NodeSearch";

export interface GraphEdge { id: string; from: { node: string; port: string }; to: { node: string; port: string } }
export interface NodeGraph { nodes: GraphNodeData[]; edges: GraphEdge[] }
export interface GraphView { x: number; y: number; zoom: number }

/** Interactive node-graph surface: grid, pan/zoom, box select, move, drag-to-wire / re-plug, collapse, minimap, zoom HUD. */
export interface NodeCanvasProps {
  /** Controlled graph. Omit and use defaultGraph for uncontrolled. */
  graph?: NodeGraph;
  defaultGraph?: NodeGraph;
  onGraphChange?: (g: NodeGraph) => void;
  /** Selected node ids; the last one is primary. */
  selection?: string[];
  onSelectionChange?: (ids: string[]) => void;
  /** Initial pan/zoom. Omit to frame all nodes on mount. */
  defaultView?: GraphView;
  onViewChange?: (v: GraphView) => void;
  minimap?: boolean;
  /** Bottom-left zoom −/%/+ and frame keys. */
  controls?: boolean;
  fitOnMount?: boolean;
  /** Top-left HUD slot (e.g. a Breadcrumb). */
  overlay?: React.ReactNode;
  /** Nodes offered by add-node search (Tab, dbl-click empty, wire dropped on empty). Omit to disable search. */
  library?: GraphNodeTemplate[];
  /** Search lists this short or shorter show whole without a search field. Default 12. */
  searchThreshold?: number;
  /** Give it a size — it fills nothing on its own. */
  style?: React.CSSProperties;
}

export declare function NodeCanvas(props: NodeCanvasProps): React.JSX.Element;
