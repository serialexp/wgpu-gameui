import * as React from "react";
import { ThumbProps } from "./Thumb";

/** Dense selectable list (a.k.a. list, list box, grouped list, session list): 22px rows (34px two-line), match highlight, focus-aware selection, keyboard nav, drawn overlay scrollbar. Optional group header and "N older" rows. Virtualize in implementation — the look is the same. */
export interface ListViewProps {
  /** `disabled`: dimmed, not selectable/openable, skipped by ↑/↓. `reason` becomes the row tooltip. */
  items: { id: string; /** "header": group row (chevron, thumb, bold label, meta = count). "more": dim "12 older" row. Both call onExpand and are skipped by ↑/↓. */ kind?: "header" | "more"; /** header only */ collapsed?: boolean; label: string; sub?: string; meta?: React.ReactNode; glyph?: string; /** Leading tile (image/monogram/swatch/slot); replaces glyph. Sized 14, or 26 when twoLine. */ thumb?: ThumbProps; mono?: boolean; disabled?: boolean; reason?: string }[];
  selected?: string;
  onSelect?: (id: string) => void;
  /** Header or "more" row clicked; ←/→ on a row collapses/expands its group. Caller rebuilds items. */
  onExpand?: (id: string) => void;
  /** Enter / double-click. */
  onOpen?: (id: string) => void;
  /** Search query — first match in each label is tinted accent. */
  highlight?: string;
  /** 34px rows with a mono `sub` line (path, id, preview). */
  twoLine?: boolean;
  /** Shown when items is empty — say what was searched: `No projects match "zz"`. */
  empty?: React.ReactNode;
  /** Force focus look. Default: tracks real focus — accent when focused, neutral held fill when not. */
  focused?: boolean;
  style?: React.CSSProperties;
}

export declare function ListView(props: ListViewProps): React.JSX.Element;
