// Port of components/layout/ScrollArea.jsx (Forge DS snapshot 1797569150-6948).
//
// Native bars hidden; the bar is drawn as the renderer must draw it: a sunken 13px gutter,
// hollow step keys at each end, a raised thumb (min 22px). Overlay mode: 9px, no steps.
// Scrolling is the one animated thing in Forge: wheel, thumb drag and step keys settle to their
// target over --scroll-settle (220ms) ease-out; new input retargets. Reduced motion: instant.
// Overlay bars float over content. The content owns clearance: ScrollArea publishes --scroll-gutter
// (13px for a persistent overlay bar, 0 for a gutter bar or a fading one) and rows pad their
// right edge by it so right-aligned text never sits under the thumb. Backgrounds stay full-bleed.
//
// Upstream re-measures in an effect keyed on `children`, i.e. after every parent render. Solid
// does not re-run components, so a MutationObserver on the content and a ResizeObserver on the
// scroller stand in for it: same immediate measure plus the 60ms settle measure.

import { createEffect, createMemo, createSignal, type JSX, mergeProps, onCleanup, onMount } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { Key } from "../keys/Key.tsx";

/**
 * Tall well with a drawn scrollbar. Default: 13px gutter column (step keys + raised thumb) — content never goes under it.
 * overlay: 9px thumb floating over the content, always visible. The CONTENT must reserve room for it:
 * ScrollArea sets the CSS variable --scroll-gutter on its scroller (13px for a persistent overlay, 0px otherwise);
 * pad the right edge of rows / right-aligned text by var(--scroll-gutter, 0px). Row backgrounds stay full-bleed.
 * ListView and Tree already do this.
 */
export interface ScrollAreaProps {
  height?: number;
  /** Float a 9px thumb over the content instead of reserving a gutter column. Content pads by --scroll-gutter. */
  overlay?: boolean;
  /** With overlay: hide the thumb when idle, show on scroll/hover. --scroll-gutter becomes 0. Default false — a hidden bar hides that the area scrolls; use only where content is obviously long. */
  fade?: boolean;
  children?: JSX.Element;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
}

interface Metrics {
  top: number;
  ch: number;
  sh: number;
}

const STEP_PX = 34;

export function ScrollArea(rawProps: ScrollAreaProps): JSX.Element {
  const props = mergeProps({ height: 176, overlay: false, fade: false }, rawProps);
  const fading = () => props.overlay && props.fade;
  const [awake, setAwake] = createSignal(false);
  let nap: ReturnType<typeof setTimeout> | undefined;
  const wake = () => {
    if (!fading()) return;
    setAwake(true);
    clearTimeout(nap);
    nap = setTimeout(() => setAwake(false), 800);
  };
  let el: HTMLDivElement | undefined;
  const [m, setM] = createSignal<Metrics>({ top: 0, ch: 1, sh: 1 });
  const [hover, setHover] = createSignal(false);
  const [drag, setDrag] = createSignal<{ y: number; t: number } | null>(null);
  let tgt: number | null = null;
  let anim = 0;
  const read = () => {
    if (el) setM({ top: el.scrollTop, ch: el.clientHeight, sh: el.scrollHeight });
  };
  const measure = () => {
    wake();
    read();
  };
  const scrollTo = (target: number): boolean => {
    const e = el;
    if (!e) return false;
    const from = e.scrollTop;
    const to = Math.max(0, Math.min(e.scrollHeight - e.clientHeight, target));
    if (Math.abs(to - (tgt != null ? tgt : from)) < 0.5) return false;
    tgt = to;
    const dur = parseFloat(getComputedStyle(e).getPropertyValue("--scroll-settle")) || 220;
    if (window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) {
      e.scrollTop = to;
      tgt = null;
      measure();
      return true;
    }
    cancelAnimationFrame(anim);
    const t0 = performance.now();
    const tick = (now: number) => {
      const p = Math.min(1, (now - t0) / dur);
      e.scrollTop = from + (to - from) * (1 - (1 - p) ** 3);
      measure();
      if (p < 1) anim = requestAnimationFrame(tick);
      else tgt = null;
    };
    anim = requestAnimationFrame(tick);
    return true;
  };

  onMount(() => {
    const e = el;
    if (!e) return;
    let settle: ReturnType<typeof setTimeout> | undefined;
    const remeasure = () => {
      read();
      clearTimeout(settle);
      settle = setTimeout(measure, 60);
    };
    remeasure();
    const mo = new MutationObserver(remeasure);
    mo.observe(e, { childList: true, subtree: true, characterData: true });
    const ro = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(remeasure);
    ro?.observe(e);
    const wheel = (ev: WheelEvent) => {
      if (ev.ctrlKey) return;
      const d = ev.deltaY * (ev.deltaMode === 1 ? 16 : ev.deltaMode === 2 ? e.clientHeight : 1);
      if (scrollTo((tgt != null ? tgt : e.scrollTop) + d)) ev.preventDefault();
    };
    e.addEventListener("wheel", wheel, { passive: false });
    onCleanup(() => {
      e.removeEventListener("wheel", wheel);
      cancelAnimationFrame(anim);
      mo.disconnect();
      ro?.disconnect();
      clearTimeout(settle);
      clearTimeout(nap);
    });
  });

  const th = () => (props.overlay ? 9 : 13);
  const step = () => (props.overlay ? 0 : th());
  const track = () => Math.max(0, m().ch - step() * 2);
  const can = () => m().sh - m().ch > 1;
  const thumb = () => Math.max(22, Math.round(track() * Math.min(1, m().ch / m().sh)));
  // The thumb tracks the pointer; content settles behind it.
  const off = createMemo(() => {
    const { top, ch, sh } = m();
    const shownTop = drag() && tgt != null ? tgt : top;
    return Math.round((track() - thumb()) * Math.min(1, shownTop / Math.max(1, sh - ch)));
  });

  createEffect(() => {
    const d = drag();
    if (!d) return;
    const mv = (ev: MouseEvent) => {
      const e = el;
      if (!e) return;
      const f = Math.min(1, Math.max(0, (d.t + ev.clientY - d.y) / Math.max(1, track() - thumb())));
      scrollTo(f * (e.scrollHeight - e.clientHeight));
    };
    const up = () => setDrag(null);
    window.addEventListener("mousemove", mv);
    window.addEventListener("mouseup", up);
    onCleanup(() => {
      window.removeEventListener("mousemove", mv);
      window.removeEventListener("mouseup", up);
    });
  });

  const face = (): SxStyle =>
    drag()
      ? {
          background: "linear-gradient(180deg, rgba(255,255,255,0.1), rgba(255,255,255,0.04))",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.07), inset 0 2px 4px rgba(0,0,0,0.45)",
        }
      : hover()
        ? {
            background: "linear-gradient(180deg, rgba(255,255,255,0.25), rgba(255,255,255,0.11))",
            boxShadow: "inset 0 1px 0 rgba(255,255,255,0.3), inset 0 -1px 0 rgba(0,0,0,0.3)",
          }
        : {
            background: "linear-gradient(180deg, rgba(255,255,255,0.19), rgba(255,255,255,0.07))",
            boxShadow: "inset 0 1px 0 rgba(255,255,255,0.22), inset 0 -1px 0 rgba(0,0,0,0.3)",
          };
  const thumbEl = () => (
    <span
      data-scroll-thumb=""
      onMouseDown={(e) => {
        e.preventDefault();
        e.stopPropagation();
        setDrag({ y: e.clientY, t: off() });
      }}
      onMouseEnter={() => setHover(true)}
      onMouseLeave={() => setHover(false)}
      style={sx(
        {
          position: "absolute",
          left: props.overlay ? 0 : "2px",
          right: props.overlay ? 0 : "2px",
          top: `${off()}px`,
          height: `${thumb()}px`,
          borderRadius: "var(--radius)",
          border: "1px solid rgba(0,0,0,0.55)",
          boxSizing: "border-box",
          display: can() ? "block" : "none",
        },
        face(),
      )}
    />
  );
  const stepBy = (d: number) => () => {
    const e = el;
    if (e) scrollTo((tgt != null ? tgt : e.scrollTop) + d * STEP_PX);
  };
  return (
    <div
      style={sx(
        {
          position: "relative",
          display: "grid",
          gridTemplateColumns: props.overlay ? "minmax(0, 1fr)" : "minmax(0, 1fr) 13px",
          height: `${props.height}px`,
          borderRadius: "var(--radius)",
          background: "var(--well-deep)",
          border: "1px solid var(--edge-hard)",
          boxShadow: "var(--well-inset-tall)",
          overflow: "hidden",
        },
        props.style,
      )}
    >
      <div
        ref={el}
        onScroll={measure}
        class="forge-noscrollbar"
        style={sx({
          overflowY: "auto",
          scrollbarWidth: "none",
          "--scroll-gutter": props.overlay && !props.fade ? "13px" : "0px",
        })}
      >
        {props.children}
      </div>
      {props.overlay ? (
        <span
          onMouseEnter={wake}
          onMouseMove={wake}
          style={sx({
            position: "absolute",
            top: "2px",
            bottom: "2px",
            right: "2px",
            width: `${th()}px`,
            display: can() ? "block" : "none",
            opacity: !fading() || awake() || hover() || drag() ? 1 : 0,
            transition: "opacity 160ms ease-out",
          })}
        >
          {thumbEl()}
        </span>
      ) : (
        <div
          style={sx({
            display: "flex",
            flexDirection: "column",
            background: "rgba(0,0,0,0.46)",
            boxShadow: "inset 1px 0 0 rgba(0,0,0,0.6), inset -1px 0 0 rgba(255,255,255,0.05)",
          })}
        >
          <Key hollow travel={1} size={13} pad="0" fontSize={6} color="var(--ink-chip)" onClick={stepBy(-1)}>
            ▲
          </Key>
          <span style={sx({ position: "relative", flex: 1, boxShadow: "inset 0 1px 3px rgba(0,0,0,0.5)" })}>
            {thumbEl()}
          </span>
          <Key hollow travel={1} size={13} pad="0" fontSize={6} color="var(--ink-chip)" onClick={stepBy(1)}>
            ▼
          </Key>
        </div>
      )}
    </div>
  );
}
