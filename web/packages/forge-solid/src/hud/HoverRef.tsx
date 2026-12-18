// Port of components/hud/HoverRef.jsx (Forge DS snapshot 1797569150-6948).
//
// Highlighted inline term that opens a stat card on hover (game log / codex / tooltip text).
// Opens after `delay` ms, has a 120ms grace so the pointer can travel into the card, and stays open while the card is hovered.
// Refs inside a card open child cards and keep every ancestor open (CK3-style nesting). Click pins a card; Esc closes pins.
// Keyboard: Tab focuses the term and opens it; Enter pins.
//
// The card mounts only while open (through ForgePortal, so it takes the nearest ThemeRoot's theme),
// and `content` / `card` are read inside it: a closed term costs one span. Nesting works through
// the owner tree, so a nested term must be created inside the card. JSX written inline in the
// `card` / `content` prop is; a card object built ahead of time should give `body` as a function.

import {
  createContext,
  createEffect,
  createMemo,
  createSignal,
  For,
  type JSX,
  mergeProps,
  onCleanup,
  Show,
  useContext,
} from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { ForgePortal } from "../foundation/theme.tsx";
import { Icon } from "../keys/Icon.tsx";
import { StatBar, type StatBarTone } from "./StatBar.tsx";

interface PopHold {
  hold: (on: boolean) => void;
}
const PopCtx = createContext<PopHold | null>(null);
const caps: SxStyle = {
  fontFamily: "var(--font-mono)",
  fontSize: "var(--text-caption)",
  letterSpacing: "var(--track-caption)",
  textTransform: "uppercase",
};
type StatTone = "good" | "bad" | "warn" | "accent";
const TONE: Record<StatTone, string> = {
  good: "var(--ok)",
  bad: "var(--danger-text)",
  warn: "var(--warn-meta)",
  accent: "var(--accent)",
};

export interface HoverRefMeter {
  label: string;
  value: number;
  max?: number;
  low?: number;
  critical?: number;
  tone?: StatBarTone;
  format?: (v: number) => string;
}

export interface HoverRefCard {
  title: JSX.Element;
  /** Mono caps line under the title, e.g. "Resource · Material". */
  subtitle?: string;
  /** Phosphor name, drawn fill in a small well. */
  icon?: string;
  /** Title + icon + top edge colour. Usually the same as the term's `colour`. */
  colour?: string;
  /** [label, value, tone?] rows. tone: "good" | "bad" | "warn" | "accent". */
  stats?: [string, JSX.Element, StatTone?][];
  /** StatBar props per row (label, value, max, low, critical, tone, format). */
  meters?: HoverRefMeter[];
  /** Description. May contain nested HoverRefs; a function renders on open, inside the card (port addition, see header). */
  body?: JSX.Element | (() => JSX.Element);
  /** Dim italic flavour / hint line. */
  footer?: JSX.Element;
}

/** Highlighted inline term (game log, codex, tooltip prose) that opens a stat card on hover. 120ms grace into the card; refs inside a card open child cards and keep ancestors open. Click or Enter pins; Esc closes. */
export interface HoverRefProps {
  children: JSX.Element;
  /** Standard card layout. */
  card?: HoverRefCard;
  /** Custom card content instead of `card`; a function renders lazily on open. */
  content?: JSX.Element | (() => JSX.Element);
  /** Term ink. Use one colour per kind (item, agent, resource). Default --accent-match. */
  colour?: string;
  /** Hover-open delay ms. Default 220. */
  delay?: number;
  /** Card width px. Default 240. */
  width?: number;
  /** Preferred side; flips when there's no room. Default "bottom". */
  side?: "bottom" | "top";
  underline?: "dotted" | "solid" | "dashed" | "none";
  onClick?: (e: MouseEvent) => void;
}

function Card(p: { card: HoverRefCard }): JSX.Element {
  const c = () => p.card;
  const body = () => {
    const b = c().body;
    return typeof b === "function" ? (b as () => JSX.Element)() : b;
  };
  return (
    <>
      <div style={sx({ display: "flex", alignItems: "center", gap: "8px" })}>
        <Show when={c().icon}>
          <span
            style={sx({
              width: "26px",
              height: "26px",
              flexShrink: 0,
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
              borderRadius: "var(--radius)",
              background: "var(--well)",
              boxShadow: "var(--well-inset-row)",
              color: c().colour || "var(--ink-icon)",
            })}
          >
            <Icon name={c().icon ?? ""} weight="fill" size={15} />
          </span>
        </Show>
        <div style={sx({ display: "flex", flexDirection: "column", gap: "1px", minWidth: 0 })}>
          <span style={sx({ fontSize: "var(--text-body)", fontWeight: 500, color: c().colour || "var(--ink-max)" })}>
            {c().title}
          </span>
          <Show when={c().subtitle}>
            <span style={sx(caps, { color: "var(--ink-caption)" })}>{c().subtitle}</span>
          </Show>
        </div>
      </div>
      <Show when={c().stats?.length}>
        <div style={sx({ display: "flex", flexDirection: "column", gap: "1px" })}>
          <For each={c().stats}>
            {([k, v, tone]) => (
              <div
                style={sx({ display: "flex", gap: "14px", fontSize: "var(--text-row)", minHeight: "16px", alignItems: "center" })}
              >
                <span style={sx({ color: "var(--ink-2)" })}>{k}</span>
                <span
                  style={sx({
                    marginLeft: "auto",
                    fontFamily: "var(--font-mono)",
                    fontSize: "var(--text-meta)",
                    fontVariantNumeric: "tabular-nums",
                    color: (tone && TONE[tone]) || "var(--ink-value)",
                  })}
                >
                  {v}
                </span>
              </div>
            )}
          </For>
        </div>
      </Show>
      <Show when={c().meters?.length}>
        <div style={sx({ display: "flex", flexDirection: "column", gap: "2px" })}>
          <For each={c().meters}>{(m) => <StatBar labelWidth={64} {...m} />}</For>
        </div>
      </Show>
      <Show when={c().body}>
        <div style={sx({ fontSize: "var(--text-row)", lineHeight: "16px", color: "var(--ink-row)", textWrap: "pretty" })}>
          {body()}
        </div>
      </Show>
      <Show when={c().footer}>
        <div style={sx({ fontSize: "var(--text-row)", color: "var(--ink-dim)", fontStyle: "italic", textWrap: "pretty" })}>
          {c().footer}
        </div>
      </Show>
    </>
  );
}

export function HoverRef(rawProps: HoverRefProps): JSX.Element {
  const props = mergeProps(
    { delay: 220, width: 240, side: "bottom" as const, underline: "dotted" as NonNullable<HoverRefProps["underline"]> },
    rawProps,
  );
  const parent = useContext(PopCtx);
  let term: HTMLSpanElement | undefined;
  const [open, setOpen] = createSignal(false);
  const [pinned, setPinned] = createSignal(false);
  const [hold, setHold] = createSignal(0);
  const over = { term: false, pop: false };
  let timer: ReturnType<typeof setTimeout> | undefined;
  const ctx: PopHold = { hold: (on) => setHold((n) => Math.max(0, n + (on ? 1 : -1))) };
  const evaluate = () => {
    clearTimeout(timer);
    if (over.term || over.pop) {
      if (!open()) timer = setTimeout(() => setOpen(true), over.pop ? 0 : props.delay);
    } else timer = setTimeout(() => setOpen(false), 120);
  };
  onCleanup(() => clearTimeout(timer));
  const visible = createMemo(() => open() || pinned() || hold() > 0);
  createEffect(() => {
    if (!parent || !visible()) return;
    parent.hold(true);
    onCleanup(() => parent.hold(false));
  });
  createEffect(() => {
    if (!pinned()) return;
    const k = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setPinned(false);
        setOpen(false);
      }
    };
    window.addEventListener("keydown", k);
    onCleanup(() => window.removeEventListener("keydown", k));
  });
  const ink = () => props.colour || "var(--accent-match)";
  const unpin = () => {
    setPinned(false);
    setOpen(false);
  };

  // The open card. Mounted only while visible, inside the Provider, so its content (and any nested
  // term in it) is created under this term's hold context.
  const Pop = (): JSX.Element => {
    let pop: HTMLDivElement | undefined;
    const [pos, setPos] = createSignal<{ left: number; top: number } | null>(null);
    const body = createMemo(() => {
      const c = props.content;
      if (typeof c === "function") return (c as () => JSX.Element)();
      if (c != null) return c;
      const card = props.card;
      return card ? <Card card={card} /> : null;
    });
    createEffect(() => {
      const width = props.width;
      const side = props.side;
      const place = () => {
        if (!term) return;
        const r = term.getClientRects()[0] || term.getBoundingClientRect();
        const vw = window.innerWidth;
        const vh = window.innerHeight;
        const ph = pop ? pop.offsetHeight : 140;
        const below = side === "bottom" ? r.bottom + ph + 8 < vh || r.top - ph - 8 < 0 : r.top - ph - 8 < 0;
        setPos({ left: Math.max(6, Math.min(vw - width - 6, r.left - 10)), top: below ? r.bottom + 6 : r.top - ph - 6 });
      };
      place();
      const id = requestAnimationFrame(place);
      window.addEventListener("scroll", place, true);
      window.addEventListener("resize", place);
      onCleanup(() => {
        cancelAnimationFrame(id);
        window.removeEventListener("scroll", place, true);
        window.removeEventListener("resize", place);
      });
    });
    return (
      <Show when={body()}>
        <div
          ref={pop}
          role="tooltip"
          onMouseEnter={() => {
            over.pop = true;
            evaluate();
          }}
          onMouseLeave={() => {
            over.pop = false;
            evaluate();
          }}
          style={sx({
            position: "fixed",
            left: `${pos()?.left ?? -9999}px`,
            top: `${pos()?.top ?? -9999}px`,
            width: `${props.width}px`,
            boxSizing: "border-box",
            zIndex: "var(--z-tooltip)",
            padding: "9px 10px",
            display: "flex",
            flexDirection: "column",
            gap: "8px",
            borderRadius: "var(--radius-panel)",
            fontFamily: "var(--font-sans)",
            background: "var(--surface-tooltip)",
            backdropFilter: "var(--blur-tooltip)",
            border: `1px solid ${pinned() ? "var(--accent)" : "rgba(0,0,0,0.7)"}`,
            boxShadow: `${pinned() ? "0 0 0 1px var(--accent-ring), " : ""}var(--shadow-tooltip)`,
            borderTop: `2px solid ${props.colour || "rgba(255,255,255,0.12)"}`,
          })}
        >
          <Show when={pinned()}>
            <button
              type="button"
              onClick={unpin}
              title="Unpin (Esc)"
              style={sx({
                position: "absolute",
                right: "4px",
                top: "4px",
                width: "18px",
                height: "18px",
                padding: 0,
                border: 0,
                background: "none",
                cursor: "pointer",
                color: "var(--ink-dim)",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
              })}
            >
              <Icon name="push-pin" weight="fill" size={11} />
            </button>
          </Show>
          {body()}
        </div>
      </Show>
    );
  };

  const wash = () => `color-mix(in oklch, ${ink()} 16%, transparent)`;
  return (
    <>
      <span
        ref={term}
        tabIndex={0}
        role="button"
        aria-expanded={visible()}
        onMouseEnter={() => {
          over.term = true;
          evaluate();
        }}
        onMouseLeave={() => {
          over.term = false;
          evaluate();
        }}
        onFocus={() => {
          over.term = true;
          clearTimeout(timer);
          setOpen(true);
        }}
        onBlur={() => {
          over.term = false;
          evaluate();
        }}
        onClick={(e) => {
          e.stopPropagation();
          setPinned((p) => !p);
          setOpen(true);
          props.onClick?.(e);
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            setPinned((p) => !p);
          }
          if (e.key === "Escape") unpin();
        }}
        style={sx({
          color: ink(),
          cursor: "help",
          outline: "none",
          borderRadius: "var(--radius)",
          fontWeight: 500,
          textDecorationLine: props.underline === "none" ? "none" : "underline",
          textDecorationStyle: props.underline,
          textDecorationColor: `color-mix(in oklch, ${ink()} 55%, transparent)`,
          textUnderlineOffset: "3px",
          textDecorationThickness: "1px",
          background: visible() ? wash() : "transparent",
          boxShadow: visible() ? `0 0 0 2px ${wash()}` : "none",
        })}
      >
        {props.children}
      </span>
      <Show when={visible()}>
        <ForgePortal>
          <PopCtx.Provider value={ctx}>
            <Pop />
          </PopCtx.Provider>
        </ForgePortal>
      </Show>
    </>
  );
}
