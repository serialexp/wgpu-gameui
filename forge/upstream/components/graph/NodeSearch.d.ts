import * as React from "react";
import { GraphNodeData } from "./GraphNode";
import { GraphPortType } from "./GraphPort";

/** A node the user can add: a GraphNodeData without id/x/y, plus a unique `type` key. */
export type GraphNodeTemplate = Omit<GraphNodeData, "id" | "x" | "y"> & {
  type: string;
  /** Section header in the unfiltered list. Default: label of `category`. */
  group?: string;
  /** Extra search terms. */
  tags?: string[];
};

/** Add-node popup: whole grouped list when short, focused search when long; filters to compatible nodes when a wire is in hand. */
export interface NodeSearchProps {
  /** Canvas-local point; flips to stay inside its offset parent. */
  x?: number;
  y?: number;
  library: GraphNodeTemplate[];
  /** The wire end being dropped — only nodes with a compatible port on the far side are listed. */
  from?: { side: "in" | "out"; type: GraphPortType } | null;
  /** Lists of this many or fewer show whole, without a search field. Default 12. */
  threshold?: number;
  /** portId = the port on the new node the wire should plug into (null without `from`). */
  onPick?: (tpl: GraphNodeTemplate, portId: string | null) => void;
  onClose?: () => void;
  style?: React.CSSProperties;
}

export declare function NodeSearch(props: NodeSearchProps): React.JSX.Element;
