// Port of components/mobile/SplitView.jsx (Forge DS snapshot 1797569150-6948).
//
// Touch master–detail. Wide (≥ breakpoint): list column + detail side by side, split by a carved seam.
// Narrow: one pane at a time — `showDetail` pushes the detail over the list (back = onBack in its AppBar).
// Each pane brings its own AppBar; SplitView owns only geometry.
//
// Upstream returns two trees with the same shape (a root div holding a master and a detail div), so
// React keeps both panes' contents mounted when the width crosses the breakpoint. The port keeps
// one tree whose styles follow the width, which does the same: crossing the breakpoint never
// remounts the master list (its scroll and state survive).

import { createSignal, type JSX, mergeProps, onCleanup, onMount, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";

/** Touch master–detail (a.k.a. split view, list–detail, two-pane). Side by side when the container is ≥ breakpoint; below it, one pane at a time with the detail pushed over the list. Each pane brings its own AppBar. */
export interface SplitViewProps {
  /** List pane — usually AppBar + ListRows. */
  master: JSX.Element;
  /** Detail pane — AppBar (with a ‹ back cell that only matters when stacked) + content. */
  detail?: JSX.Element;
  /** Stacked only: detail is pushed over the list. Ignored side by side (detail always shows). */
  showDetail?: boolean;
  /** Default 300. */
  masterWidth?: number | string;
  /** Container width in pt at which panes sit side by side. Default 700. */
  breakpoint?: number;
  /** Side by side with no detail selected. */
  empty?: JSX.Element;
}

const PANE: SxStyle = { minWidth: 0, minHeight: 0, display: "flex", flexDirection: "column", overflow: "hidden" };
const SLIDE = "transform 240ms cubic-bezier(.2,.8,.2,1)";

export function SplitView(rawProps: SplitViewProps): JSX.Element {
  const props = mergeProps({ showDetail: false, masterWidth: 300 as number | string, breakpoint: 700 }, rawProps);
  let el: HTMLDivElement | undefined;
  // Upstream's starting width: side by side until the first measurement says otherwise.
  const [w, setW] = createSignal(1024);
  onMount(() => {
    if (!el || typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(([e]) => setW(e.contentRect.width));
    ro.observe(el);
    onCleanup(() => ro.disconnect());
  });
  const wide = () => w() >= props.breakpoint;
  const stackedOpen = () => !wide() && props.showDetail;
  return (
    <div
      ref={el}
      data-split={wide() ? "side" : "stack"}
      style={sx({
        flex: 1,
        minHeight: 0,
        position: wide() ? undefined : "relative",
        display: "flex",
        flexDirection: wide() ? undefined : "column",
        overflow: "hidden",
      })}
    >
      <div
        aria-hidden={stackedOpen() || undefined}
        style={sx(
          PANE,
          wide()
            ? {
                width: typeof props.masterWidth === "number" ? `${props.masterWidth}px` : props.masterWidth,
                flex: "none",
                borderRight: "1px solid #040506",
                boxShadow: "1px 0 0 rgba(255,255,255,0.04)",
              }
            : {
                position: "absolute",
                inset: 0,
                transform: props.showDetail ? "translateX(-25%)" : "none",
                transition: SLIDE,
              },
        )}
      >
        {props.master}
      </div>
      <div
        style={sx(
          PANE,
          wide()
            ? { flex: 1 }
            : {
                position: "absolute",
                inset: 0,
                background: "var(--surface-app)",
                transform: props.showDetail ? "none" : "translateX(100%)",
                transition: SLIDE,
                boxShadow: props.showDetail ? "-12px 0 24px rgba(0,0,0,0.45)" : "none",
              },
        )}
      >
        <Show when={wide() || props.showDetail}>
          {/* The callback reuses the element `when` built: reading `props.detail` again would build a second one. */}
          <Show when={props.detail} fallback={wide() ? props.empty : null}>
            {(d) => d()}
          </Show>
        </Show>
      </div>
    </div>
  );
}
