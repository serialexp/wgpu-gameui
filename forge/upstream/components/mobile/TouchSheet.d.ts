import * as React from "react";
import { AppBarAction } from "./AppBar";

/** Touch modal sheet (a.k.a. form sheet, bottom sheet, picker). Scrim + surface headed by an AppBar. Desktop uses Modal. */
export interface TouchSheetProps {
  open?: boolean;
  /** Scrim tap, ✕ cell, Escape. */
  onClose?: () => void;
  /** Set on a pushed step: the leading cell becomes ‹ Back and Escape goes back. */
  onBack?: () => void;
  title: React.ReactNode;
  subtitle?: React.ReactNode;
  /** AppBar cells on the right, e.g. Reload. ≤ 2. */
  trailing?: AppBarAction[];
  /** form: centred top-aligned card (tablet). bottom: rises from the bottom with a grabber (phone). auto: form when the container is ≥ 600pt wide. Default auto. */
  layout?: "auto" | "form" | "bottom";
  /** form width. Default 560. */
  width?: number | string;
  /** Position absolute in the nearest positioned parent instead of fixed to the viewport (specimens, split views). */
  contained?: boolean;
  safeTop?: number;
  safeBottom?: number;
  /** ListSection / ListRow content. Scrolls. */
  children?: React.ReactNode;
}

export declare function TouchSheet(props: TouchSheetProps): React.JSX.Element | null;
