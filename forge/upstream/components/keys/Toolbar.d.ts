import * as React from "react";

/** Latching tool strip sunk in a well; exactly one tool held. */
export interface ToolbarProps {
  tools: { id: string;
  glyph?: string;
  title?: string;
  separator?: boolean }[];
  value?: string;
  onChange?: (id: string) => void;
  vertical?: boolean;
  tone?: "default" | "latch";
}

export declare function Toolbar(props: ToolbarProps): React.JSX.Element;
