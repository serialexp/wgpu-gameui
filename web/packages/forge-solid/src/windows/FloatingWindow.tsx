// Port of components/windows/FloatingWindow.jsx (Forge DS snapshot 1797569150-6948).
//
// Non-modal tool window floating over the viewport. No backdrop — the scene stays live
// underneath. Title bar is the drag handle (clamped so it can never leave its parent);
// double-click or the disclosure glyph shades it to the title bar. Sits above docks,
// below menus and tooltips (--z-window). Inactive windows dim their title and lighten
// their shadow; the live drag lights the title's top edge in accent.
// Two kinds, visibly different so nobody tries to dock the wrong one:
//   operation (default) — a one-off task with a commit footer. Glassy sheet surface, plain
//     bright title, never docks. Dragged over a dock, the host sets `refusing` (not-allowed cursor).
//   panel — a torn-off dock tab. Opaque dock surface, and the title IS a dock tab chip with a ⠿
//     grip, grab cursor. It reads as a piece of a dock because it is one.
// Docking: a host drives `live` while a torn-off dock tab follows the pointer, sets `docking`
// while the pointer is over a valid dock target (window goes translucent so the target reads),
// and receives onMove(p, event) / onDragEnd(p, event) to hit-test docks.

import { createEffect, createSignal, type JSX, mergeProps, on, onCleanup, Show, untrack } from "solid-js";
import { stopAtSurface } from "../foundation/surface.ts";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";

/** Non-modal, draggable, resizable tool window floating over the viewport; shades to its title bar. */
export interface FloatingWindowProps {
  title: JSX.Element;
  children?: JSX.Element;
  /** Right-aligned footer keys (Cancel · Apply). */
  footer?: JSX.Element;
  /** Left footer readout, mono 10px. */
  meta?: JSX.Element;
  x?: number;
  y?: number;
  width?: number;
  /** Omit to size to content. */
  height?: number;
  minWidth?: number;
  minHeight?: number;
  /** Front-most window. Inactive windows dim their title and shadow. */
  active?: boolean;
  collapsed?: boolean;
  defaultCollapsed?: boolean;
  resizable?: boolean;
  onCollapse?: (collapsed: boolean) => void;
  onClose?: () => void;
  onFocus?: () => void;
  /** "operation" (default): one-off task with a footer, never docks — glass sheet, plain title.
   *  "panel": torn-off dock tab — opaque dock surface, title drawn as a tab chip with ⠿ grip. */
  kind?: "operation" | "panel";
  /** Operation window dragged over a dock — not-allowed cursor. */
  refusing?: boolean;
  /** Host-driven drag look (torn-off tab following the pointer). */
  live?: boolean;
  /** Pointer is over a valid dock target — window goes translucent. */
  docking?: boolean;
  /** No body padding/gap — for dock panel content (zebra rows). */
  flush?: boolean;
  /** Shows a title-bar key that returns the window to its dock. */
  onDock?: () => void;
  /** Glyph for the dock key — ◧ left, ◨ right, ▤ bottom. */
  dockGlyph?: string;
  onMove?: (p: { x: number; y: number }, e: MouseEvent) => void;
  onDragEnd?: (p: { x: number; y: number }, e: MouseEvent) => void;
  onResize?: (s: { w: number; h: number }) => void;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
}

function TitleKey(props: { glyph: string; onClick: () => void; title: string }): JSX.Element {
  const [h, setH] = createSignal(false);
  return (
    <span
      title={props.title}
      // The press must reach neither the title bar's drag nor the window's onFocus.
      onMouseDown={stopAtSurface}
      onClick={() => props.onClick()}
      onMouseEnter={() => setH(true)}
      onMouseLeave={() => setH(false)}
      style={sx({
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        flex: "none",
        width: "var(--key-header)",
        height: "var(--key-header)",
        borderRadius: "var(--radius)",
        fontSize: "10px",
        cursor: "pointer",
        background: h() ? "#34383b" : "transparent",
        color: h() ? "var(--ink-value)" : "var(--ink-body-2)",
      })}
    >
      {renderGlyph(props.glyph)}
    </span>
  );
}

export function FloatingWindow(rawProps: FloatingWindowProps): JSX.Element {
  const props = mergeProps(
    {
      x: 24,
      y: 24,
      width: 264,
      minWidth: 200,
      minHeight: 120,
      active: true,
      defaultCollapsed: false,
      kind: "operation" as const,
      live: false,
      docking: false,
      refusing: false,
      flush: false,
      dockGlyph: "⇲",
      resizable: true,
    },
    rawProps,
  );
  let el: HTMLDivElement | undefined;
  const [pos, setPos] = createSignal(untrack(() => ({ x: props.x, y: props.y })));
  const [size, setSize] = createSignal<{ w: number; h?: number }>(untrack(() => ({ w: props.width, h: props.height })));
  const [shadeState, setShade] = createSignal(untrack(() => props.defaultCollapsed));
  const [liveState, setLive] = createSignal<"move" | "size" | null>(null);
  const live = () => (props.live ? "move" : liveState());
  const shaded = () => (props.collapsed != null ? props.collapsed : shadeState());
  const panel = () => props.kind === "panel";
  createEffect(on([() => props.x, () => props.y], ([x, y]) => setPos({ x, y }), { defer: true }));
  createEffect(
    on(
      () => props.width,
      (w) => {
        if (w != null) setSize((s) => ({ ...s, w }));
      },
      { defer: true },
    ),
  );

  const toggle = () => {
    const n = !shaded();
    setShade(n);
    props.onCollapse?.(n);
  };
  let stop: (() => void) | null = null;
  onCleanup(() => stop?.());
  const begin = (mode: "move" | "size", e: MouseEvent) => {
    if (e.button !== 0 || !el) return;
    e.preventDefault();
    const parent = el.offsetParent as HTMLElement | null;
    const r0 = el.getBoundingClientRect();
    const sx0 = e.clientX;
    const sy0 = e.clientY;
    const p0 = { ...pos() };
    const s0 = { w: r0.width, h: r0.height };
    setLive(mode);
    let last: { x: number; y: number } | { w: number; h: number } = mode === "move" ? p0 : s0;
    const mv = (ev: MouseEvent) => {
      const dx = ev.clientX - sx0;
      const dy = ev.clientY - sy0;
      const W = parent ? parent.clientWidth : window.innerWidth;
      const H = parent ? parent.clientHeight : window.innerHeight;
      if (mode === "move") {
        const np = {
          x: Math.round(Math.min(Math.max(0, p0.x + dx), W - s0.w)),
          y: Math.round(Math.min(Math.max(0, p0.y + dy), H - 24)),
        };
        last = np;
        setPos(np);
        props.onMove?.(np, ev);
      } else {
        const ns = {
          w: Math.round(Math.min(Math.max(props.minWidth, s0.w + dx), W - p0.x)),
          h: Math.round(Math.min(Math.max(props.minHeight, s0.h + dy), H - p0.y)),
        };
        last = ns;
        setSize(ns);
        props.onResize?.(ns);
      }
    };
    const up = (ev: MouseEvent) => {
      if (mode === "move") props.onDragEnd?.(last as { x: number; y: number }, ev);
      stop?.();
    };
    stop = () => {
      setLive(null);
      window.removeEventListener("mousemove", mv);
      window.removeEventListener("mouseup", up);
      stop = null;
    };
    window.addEventListener("mousemove", mv);
    window.addEventListener("mouseup", up);
  };

  const shadow = () =>
    live() === "move"
      ? "0 24px 56px rgba(0,0,0,0.75), 0 3px 8px rgba(0,0,0,0.55), inset 0 -1px 0 rgba(0,0,0,0.5)"
      : props.active
        ? "0 16px 40px rgba(0,0,0,0.7), 0 2px 6px rgba(0,0,0,0.5), inset 0 -1px 0 rgba(0,0,0,0.5)"
        : "0 8px 22px rgba(0,0,0,0.5), inset 0 -1px 0 rgba(0,0,0,0.5)";

  return (
    <div
      ref={el}
      onMouseDown={() => props.onFocus?.()}
      style={sx(
        {
          position: "absolute",
          left: `${pos().x}px`,
          top: `${pos().y}px`,
          width: `${size().w}px`,
          height: !shaded() && size().h ? `${size().h}px` : undefined,
          zIndex: "var(--z-window)",
          display: "flex",
          flexDirection: "column",
          boxSizing: "border-box",
          borderRadius: "var(--radius-panel)",
          background: panel() ? "var(--surface-dock-opaque)" : "var(--surface-sheet)",
          backdropFilter: panel() ? undefined : "var(--blur-sheet)",
          border: "1px solid var(--edge-sheet)",
          boxShadow: shadow(),
          overflow: "hidden",
          opacity: props.docking ? 0.55 : 1,
        },
        props.style,
      )}
    >
      <div
        onMouseDown={(e) => begin("move", e)}
        onDblClick={toggle}
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: "4px",
          height: "var(--h-dock-header)",
          padding: "0 3px 0 5px",
          flexShrink: 0,
          boxSizing: "border-box",
          background: panel()
            ? "var(--surface-dock-header-opaque)"
            : props.active
              ? "linear-gradient(180deg, rgba(255,255,255,0.075), rgba(255,255,255,0.02))"
              : "var(--surface-dock-header)",
          borderBottom: shaded() ? "none" : "1px solid #0a0b0d",
          boxShadow:
            live() === "move"
              ? "inset 0 1px 0 var(--accent-glow)"
              : `inset 0 1px 0 rgba(255,255,255,${props.active ? 0.12 : 0.07})`,
          cursor: props.refusing ? "not-allowed" : live() === "move" ? "grabbing" : panel() ? "grab" : "default",
          userSelect: "none",
        })}
      >
        <TitleKey glyph={shaded() ? "▸" : "▾"} onClick={toggle} title={shaded() ? "Expand" : "Collapse"} />
        <Show
          when={panel()}
          fallback={
            <span
              style={sx({
                flex: 1,
                minWidth: 0,
                fontSize: "var(--text-row)",
                fontWeight: 500,
                whiteSpace: "nowrap",
                overflow: "hidden",
                textOverflow: "ellipsis",
                color: props.active ? "var(--ink-title)" : "var(--ink-body-2)",
                textShadow: "var(--carve)",
              })}
            >
              {props.title}
            </span>
          }
        >
          <span style={sx({ flex: 1, minWidth: 0, display: "flex" })}>
            <span
              style={sx({
                display: "flex",
                alignItems: "center",
                gap: "5px",
                minWidth: 0,
                height: "var(--h-chip)",
                padding: "0 7px 0 5px",
                boxSizing: "border-box",
                borderRadius: "var(--radius)",
                fontSize: "11px",
                background: props.active
                  ? "linear-gradient(180deg, rgba(255,255,255,0.15), rgba(255,255,255,0.055))"
                  : "rgba(255,255,255,0.05)",
                border: "1px solid rgba(0,0,0,0.5)",
                boxShadow: props.active ? "var(--tab-active-inset)" : "none",
                color: props.active ? "var(--ink-max)" : "var(--ink-tab)",
                textShadow: "var(--carve)",
              })}
            >
              <span style={sx({ fontSize: "9px", color: "var(--ink-disabled-glyph)", textShadow: "none" })}>⠿</span>
              <span style={sx({ whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" })}>{props.title}</span>
            </span>
          </span>
        </Show>
        {props.onDock ? <TitleKey glyph={props.dockGlyph} onClick={() => props.onDock?.()} title="Return to dock" /> : null}
        {props.onClose ? <TitleKey glyph="×" onClick={() => props.onClose?.()} title="Close" /> : null}
      </div>
      <Show when={!shaded()}>
        <div
          style={sx({
            flex: 1,
            minHeight: 0,
            overflowY: "auto",
            scrollbarWidth: "none",
            padding: props.flush ? 0 : "12px var(--pad-panel) var(--pad-panel)",
            display: "flex",
            flexDirection: "column",
            gap: props.flush ? 0 : "var(--gap-section)",
          })}
        >
          {props.children}
        </div>
        <Show when={props.footer || props.meta}>
          <div
            style={sx({
              position: "relative",
              display: "flex",
              alignItems: "center",
              gap: "6px",
              padding: "8px 12px",
              flexShrink: 0,
              background: "var(--surface-status-opaque)",
              borderTop: "1px solid var(--rule)",
              boxShadow: "inset 0 1px 0 rgba(255,255,255,0.05)",
            })}
          >
            <span
              style={sx({
                flex: 1,
                minWidth: 0,
                fontFamily: "var(--font-mono)",
                fontSize: "var(--text-meta)",
                color: "var(--ink-muted)",
                whiteSpace: "nowrap",
                overflow: "hidden",
                textOverflow: "ellipsis",
              })}
            >
              {props.meta}
            </span>
            {props.footer}
          </div>
        </Show>
        <Show when={props.resizable}>
          <span
            data-resize-grip=""
            onMouseDown={(e) => {
              stopAtSurface(e);
              begin("size", e);
            }}
            style={sx({
              position: "absolute",
              right: 0,
              bottom: 0,
              width: "11px",
              height: "11px",
              cursor: "nwse-resize",
              display: "flex",
              alignItems: "flex-end",
              justifyContent: "flex-end",
              padding: "0 1px 0 0",
              boxSizing: "border-box",
              fontSize: "7px",
              lineHeight: 1,
              color: live() === "size" ? "var(--accent-grip)" : "var(--ink-disabled-glyph)",
            })}
          >
            ◢
          </span>
        </Show>
      </Show>
    </div>
  );
}
