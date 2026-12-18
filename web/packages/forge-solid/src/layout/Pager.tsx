// Port of components/layout/Pager.jsx (Forge DS snapshot 1797569150-6948).
//
// Ends pinned; a fixed-width window around the current page so the strip never reflows.
// Gaps are engraved, not raised — clicking one jumps a window.

import { createSignal, Index, type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** One cell of the strip: a page number, or an engraved gap that jumps to `gap`. */
export type PagerCell = { n: number; gap?: undefined } | { gap: number; n?: undefined };

/** The strip for `page` of `count`: every page up to 7, else both ends, a window of five and the gaps between. */
export function pagerCells(page: number, count: number): PagerCell[] {
  if (count <= 7) return Array.from({ length: count }, (_, i) => ({ n: i + 1 }));
  const lo = Math.max(2, Math.min(page - 1, count - 4));
  const hi = Math.min(count - 1, Math.max(page + 1, 5));
  const out: PagerCell[] = [{ n: 1 }];
  if (lo > 2) out.push({ gap: Math.max(1, lo - 3) });
  for (let n = lo; n <= hi; n++) out.push({ n });
  if (hi < count - 1) out.push({ gap: Math.min(count, hi + 3) });
  out.push({ n: count });
  return out;
}

function Seg(props: {
  label: string;
  held?: boolean;
  onClick: () => void;
  width?: string;
  engraved?: boolean;
  first?: boolean;
}): JSX.Element {
  const [h, setH] = createSignal(false);
  const [d, setD] = createSignal(false);
  const p = () => props.held || d();
  return (
    <span
      onClick={() => props.onClick()}
      onMouseEnter={() => setH(true)}
      onMouseLeave={() => {
        setH(false);
        setD(false);
      }}
      onMouseDown={() => setD(true)}
      onMouseUp={() => setD(false)}
      style={sx({
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        minWidth: props.width || "22px",
        height: "22px",
        padding: "0 6px",
        boxSizing: "border-box",
        cursor: "pointer",
        userSelect: "none",
        fontFamily: "var(--font-mono)",
        fontSize: "10px",
        borderLeft: props.first ? "none" : "1px solid rgba(0,0,0,0.55)",
        textShadow: "var(--carve)",
        background: props.engraved
          ? "rgba(0,0,0,0.3)"
          : props.held
            ? "linear-gradient(180deg, var(--accent-key-pressed-top), var(--accent-key-pressed-bottom))"
            : p()
              ? "var(--key-face-pressed)"
              : h()
                ? "var(--key-face-hover)"
                : "var(--key-face)",
        boxShadow: props.engraved
          ? "inset 0 1px 3px rgba(0,0,0,0.5)"
          : props.held
            ? "inset 0 2px 3px rgba(0,0,0,0.3)"
            : p()
              ? "var(--key-inset-pressed)"
              : h()
                ? "var(--key-inset-hover)"
                : "var(--key-inset)",
        color: props.held
          ? "var(--ink-on-accent-key)"
          : props.engraved
            ? "var(--ink-caption)"
            : h()
              ? "var(--ink-max)"
              : "var(--ink-emph)",
        fontWeight: props.held ? 600 : 400,
      })}
    >
      {props.label}
    </span>
  );
}

/** Fixed-width page strip; ends pinned, gaps engraved. */
export interface PagerProps {
  page: number;
  count: number;
  onChange?: (page: number) => void;
}

export function Pager(rawProps: PagerProps): JSX.Element {
  const props = mergeProps({ page: 1, count: 1 }, rawProps);
  const set = (n: number) => props.onChange?.(Math.max(1, Math.min(props.count, n)));
  const w = () => `${String(props.count).length * 7 + 12}px`;
  return (
    <span
      style={sx({
        display: "inline-flex",
        alignItems: "stretch",
        borderRadius: "var(--radius)",
        overflow: "hidden",
        border: "1px solid var(--well-border)",
        boxShadow: "0 1px 0 rgba(255,255,255,0.06), 0 2px 3px rgba(0,0,0,0.4)",
      })}
    >
      <Seg first label="◀" onClick={() => set(props.page - 1)} />
      <Index each={pagerCells(props.page, props.count)}>
        {(c) => (
          <Seg
            engraved={c().gap != null}
            label={c().gap != null ? "···" : String(c().n)}
            width={w()}
            held={c().n === props.page}
            onClick={() => {
              const cell = c();
              set(cell.gap != null ? cell.gap : cell.n);
            }}
          />
        )}
      </Index>
      <Seg label="▶" onClick={() => set(props.page + 1)} />
    </span>
  );
}
