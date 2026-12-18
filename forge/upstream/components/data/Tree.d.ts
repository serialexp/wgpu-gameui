import * as React from "react";
import { ThumbProps } from "./Thumb";

/** Outliner tree, 22px rows. */
export interface TreeProps {
  nodes: { id: string;
  label: string;
  glyph?: string;
  /** 14px leading tile; replaces glyph. */
  thumb?: ThumbProps;
  children?: any[];
  /** Dimmed, never selects. A disabled group still expands. */
  disabled?: boolean;
  /** Row tooltip when disabled. */
  reason?: string }[];
  selected?: string;
  onSelect?: (id: string) => void;
  defaultOpen?: Record<string, boolean>;
  /** Right-edge ◉ visibility eye (outliner). Off for filesystem / non-scene trees. Default true. */
  visibility?: boolean;
}

export declare function Tree(props: TreeProps): React.JSX.Element;
