import * as React from "react";

/** Square glyph-only key: 24 toolbar, 18 status toggle, 17 header/inline. */
export interface IconKeyProps {
  glyph: React.ReactNode;
  size?: 24 | 18 | 17 | number;
  tone?: "default" | "accent" | "danger" | "ghost" | "sunken" | "latch";
  held?: boolean;
  hollow?: boolean;
  disabled?: boolean;
  travel?: number;
  title?: string;
  onClick?: () => void;
}

export declare function IconKey(props: IconKeyProps): React.JSX.Element;
