// Port of components/mobile/TouchSheet.jsx (Forge DS snapshot 1797569150-6948).
//
// Touch modal sheet: scrim + raised surface headed by an AppBar. "form" is a centred, top-aligned card
// (tablet); "bottom" rises from the bottom edge with a grabber (phone); "auto" picks by width (≥ 600).
// Multi-step flows swap title/children and pass onBack — the leading cell becomes ‹ instead of ✕.
//
// Additions to upstream (agent-ui's sheet needed them; docs/design/forge-web.md, Phase 4): `view`
// scrolls the body back to the top on a step change; `fill` lets the surface take the height (a
// file viewer); the sheet takes focus when it opens; safe insets take a CSS length as well as a
// number, for env(safe-area-inset-*); the head is one element (grabber + bar, never panned by the
// browser in the bottom layout), and `ref`, `headRef` and `scrimRef` hand the app the parts a
// gesture of its own needs (agent-ui pulls the head down to dismiss). Under `layout="auto"` the
// first layout is measured at once, rather than only when the ResizeObserver first reports.

import { createEffect, createMemo, createSignal, type JSX, mergeProps, on, onCleanup, onMount, Show } from "solid-js";
import { stopAtSurface } from "../foundation/surface.ts";
import { sx } from "../foundation/sx.ts";
import { AppBar, type AppBarAction } from "./AppBar.tsx";

/** Touch modal sheet (a.k.a. form sheet, bottom sheet, picker). Scrim + surface headed by an AppBar. Desktop uses Modal. */
export interface TouchSheetProps {
  open?: boolean;
  /** Scrim tap, ✕ cell, Escape. */
  onClose?: () => void;
  /** Set on a pushed step: the leading cell becomes ‹ Back and Escape goes back. */
  onBack?: () => void;
  title: JSX.Element;
  subtitle?: JSX.Element;
  /** AppBar cells on the right, e.g. Reload. ≤ 2. */
  trailing?: AppBarAction[];
  /** form: centred top-aligned card (tablet). bottom: rises from the bottom with a grabber (phone). auto: form when the container is ≥ 600pt wide. Default auto. */
  layout?: "auto" | "form" | "bottom";
  /** form width. Default 560. */
  width?: number | string;
  /** Position absolute in the nearest positioned parent instead of fixed to the viewport (specimens, split views). */
  contained?: boolean;
  /** OS status-bar inset: pt, or a CSS length such as "env(safe-area-inset-top, 0px)". */
  safeTop?: number | string;
  /** Home-indicator inset under the body: pt, or a CSS length. */
  safeBottom?: number | string;
  /** Names the step shown in a multi-step flow: when it changes, the body scrolls back to the top. */
  view?: unknown;
  /** The surface takes all the height the scrim leaves — for content that fills it (a file, a frame). */
  fill?: boolean;
  /** The surface (role="dialog"), for a gesture the app adds (e.g. swipe-to-dismiss). */
  ref?: (el: HTMLDivElement) => void;
  /** The head: the grabber and the AppBar, where a sheet is pulled from. */
  headRef?: (el: HTMLDivElement) => void;
  /** The scrim behind the surface. */
  scrimRef?: (el: HTMLDivElement) => void;
  /** ListSection / ListRow content. Scrolls. */
  children?: JSX.Element;
}

/** A pt count as px, or a CSS length as it is. */
function length(v: number | string): string {
  return typeof v === "number" ? `${v}px` : v;
}

/** `v` plus `px` pixels: plain arithmetic for a number, calc() for a CSS length. */
function plus(v: number | string, px: number): string {
  return typeof v === "number" ? `${v + px}px` : `calc(${length(v)} + ${px}px)`;
}

/** An observed element's border-box width. */
function borderWidth(e: ResizeObserverEntry): number {
  const box = e.borderBoxSize?.[0];
  return box ? box.inlineSize : (e.target as HTMLElement).getBoundingClientRect().width;
}

type Merged = Required<Pick<TouchSheetProps, "layout" | "width" | "contained" | "safeTop" | "safeBottom">> &
  TouchSheetProps;

function SheetBody(props: Merged): JSX.Element {
  let el: HTMLDivElement | undefined;
  let surface: HTMLDivElement | undefined;
  let body: HTMLDivElement | undefined;
  const [wide, setWide] = createSignal(true);
  // Measure only for layout="auto", re-subscribing when the layout changes (upstream's [layout, open]).
  // Deviation: upstream reads the scrim's contentRect, which leaves out the scrim's padding — and
  // the padding is 16px a side as a form card, 0 as a bottom sheet. So a container 600–631px wide
  // flipped between the two forever (form measured < 600, bottom ≥ 600). The border box is the
  // container's width, which the prop docs mean, and doesn't change with the layout.
  // Deviation: the first layout is measured at once, so a sheet opened in a narrow container
  // lays out as a bottom sheet from the start rather than a form card the observer then replaces.
  createEffect(() => {
    if (props.layout !== "auto" || !el || typeof ResizeObserver === "undefined") return;
    if (el.isConnected) setWide(el.getBoundingClientRect().width >= 600);
    const ro = new ResizeObserver(([e]) => setWide(borderWidth(e) >= 600));
    ro.observe(el, { box: "border-box" });
    onCleanup(() => ro.disconnect());
  });
  onMount(() => {
    const k = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      (props.onBack || props.onClose || (() => {}))();
    };
    window.addEventListener("keydown", k);
    onCleanup(() => window.removeEventListener("keydown", k));
    // A modal dialog takes focus when it opens, so the keyboard starts inside it.
    surface?.focus({ preventScroll: true });
  });
  createEffect(
    on(
      () => props.view,
      () => {
        if (body) body.scrollTop = 0;
      },
      { defer: true },
    ),
  );
  const form = () => props.layout === "form" || (props.layout === "auto" && wide());
  const lead = createMemo<AppBarAction>(() =>
    props.onBack
      ? { id: "back", glyph: "caret-left", label: "Back", onClick: () => props.onBack?.() }
      : { id: "close", glyph: "x", label: "Close", onClick: () => props.onClose?.() },
  );
  const leading = createMemo(() => [lead()]);
  const trailing = createMemo(() => props.trailing ?? []);
  return (
    <div
      ref={(e) => {
        el = e;
        props.scrimRef?.(e);
      }}
      onClick={() => props.onClose?.()}
      style={sx({
        position: props.contained ? "absolute" : "fixed",
        inset: 0,
        zIndex: "var(--z-modal, 50)",
        background: "rgba(2,3,4,0.62)",
        display: "flex",
        justifyContent: "center",
        alignItems: form() ? "flex-start" : "flex-end",
        padding: form() ? `${plus(props.safeTop, 72)} 16px 24px` : `${plus(props.safeTop, 24)} 0 0`,
        boxSizing: "border-box",
      })}
    >
      <div
        ref={(e) => {
          surface = e;
          props.ref?.(e);
        }}
        role="dialog"
        aria-modal="true"
        aria-label={typeof props.title === "string" ? props.title : undefined}
        tabIndex={-1}
        onClick={stopAtSurface}
        style={sx({
          width: form()
            ? `min(100%, ${typeof props.width === "number" ? `${props.width}px` : props.width})`
            : "100%",
          // Content-box, like upstream's card: the height leaves room for its borders (none at the bottom of a bottom sheet).
          height: props.fill ? (form() ? "calc(100% - 2px)" : "calc(100% - 1px)") : undefined,
          maxHeight: "100%",
          outline: "none",
          display: "flex",
          flexDirection: "column",
          overflow: "hidden",
          borderRadius: form() ? "10px" : "12px 12px 0 0",
          background: "var(--surface-dock-opaque)",
          border: "1px solid #000",
          borderBottom: form() ? "1px solid #000" : "none",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.06), 0 24px 60px rgba(0,0,0,0.6)",
        })}
      >
        <div
          ref={(e) => props.headRef?.(e)}
          data-sheet-head=""
          style={sx({ flex: "none", touchAction: form() ? undefined : "none" })}
        >
          {form() ? null : (
            <div
              data-grabber=""
              style={sx({
                height: "14px",
                flex: "none",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                background: "var(--surface-menubar)",
              })}
            >
              <span
                style={sx({
                  width: "36px",
                  height: "4px",
                  borderRadius: "2px",
                  background: "rgba(255,255,255,0.22)",
                  boxShadow: "0 1px 0 rgba(0,0,0,0.6)",
                })}
              />
            </div>
          )}
          <AppBar title={props.title} subtitle={props.subtitle} leading={leading()} trailing={trailing()} />
        </div>
        <div
          ref={body}
          style={sx({
            flex: 1,
            minHeight: 0,
            overflow: "auto",
            overscrollBehavior: "contain",
            paddingBottom: form() ? "8px" : plus(props.safeBottom, 8),
          })}
        >
          {props.children}
        </div>
      </div>
    </div>
  );
}

export function TouchSheet(rawProps: TouchSheetProps): JSX.Element {
  const props = mergeProps(
    {
      open: true,
      layout: "auto" as const,
      width: 560 as number | string,
      contained: false,
      safeTop: 0 as number | string,
      safeBottom: 0 as number | string,
    },
    rawProps,
  );
  return (
    <Show when={props.open}>
      <SheetBody {...props} />
    </Show>
  );
}
