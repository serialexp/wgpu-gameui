import * as React from "react";

/** Round raised tone badge (info / ok / warn / error). Used by Modal and the dialogs; reusable in banners, rows, empty states. */
export interface StatusIconProps {
  tone?: "info" | "ok" | "warn" | "error";
  /** px. 22 in dialogs, 14 inline in rows. Default 22. */
  size?: number;
  /** Override the tone's glyph; the tone still sets the colour. */
  glyph?: string;
  /** Tooltip + accessible label. Defaults to the tone name. */
  title?: string;
}

export declare function StatusIcon(props: StatusIconProps): React.JSX.Element;
