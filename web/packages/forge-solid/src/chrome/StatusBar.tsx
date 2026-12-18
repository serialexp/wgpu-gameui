// Port of components/chrome/StatusBar.jsx (Forge DS snapshot 1797569150-6948).
//
// 26px band, mono 10px. Left: dock toggles (latch to accent), then zones hairline-divided.
// zones = [node | { id, content, detail, title }, …] left-to-right; right = same, pushed to the end.
// A zone with `detail` becomes a button that opens a drop-up sheet anchored to it (left zones align
// left, right zones align right). One open at a time; closes on Escape, outside click, or re-click.

import { type Accessor, createEffect, createSignal, For, type JSX, mergeProps, onCleanup, type Setter, Show } from "solid-js";
import { stopAtSurface } from "../foundation/surface.ts";
import { sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";

/** A status zone that opens a drop-up detail sheet when clicked. */
export interface StatusZone {
  id?: string;
  /** What shows in the bar, e.g. "60 fps". */
  content: JSX.Element;
  /** Drop-up body — usually a <StatusDetail>. Omit for a plain zone. */
  detail?: JSX.Element;
  title?: string;
}

export interface StatusToggle {
  id: string;
  glyph: string;
  on?: boolean;
}

/** 26px mono status band with latching dock toggles and divided zones; zones with `detail` open drop-ups. */
export interface StatusBarProps {
  toggles?: StatusToggle[];
  onToggle?: (id: string) => void;
  zones?: (JSX.Element | StatusZone)[];
  right?: (JSX.Element | StatusZone)[];
}

function Toggle(props: { glyph: string; on?: boolean; onClick: () => void }): JSX.Element {
  const [h, setH] = createSignal(false);
  return (
    <span
      onClick={() => props.onClick()}
      onMouseEnter={() => setH(true)}
      onMouseLeave={() => setH(false)}
      style={sx({
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        width: "var(--key-status)",
        height: "var(--key-status)",
        borderRadius: "var(--radius)",
        cursor: "pointer",
        fontSize: "11px",
        background: props.on
          ? "linear-gradient(180deg, var(--accent-toggle-top), var(--accent-toggle-bottom))"
          : h()
            ? "#2f3338"
            : "transparent",
        border: `1px solid ${props.on ? "rgba(0,0,0,0.55)" : "transparent"}`,
        boxShadow: props.on ? "var(--key-inset-latched)" : "none",
        color: props.on ? "var(--ink-on-latch)" : h() ? "var(--ink-value)" : "var(--ink-muted)",
        boxSizing: "border-box",
      })}
    >
      {renderGlyph(props.glyph)}
    </span>
  );
}

const Div = () => (
  <span
    style={sx({ width: "1px", height: "12px", flexShrink: 0, background: "var(--rule)", boxShadow: "var(--rule-hi-v)" })}
  />
);

/** A `StatusZone` object, as opposed to a node to show as is (upstream: not a React element, has `content`). */
export function isStatusZone(z: unknown): z is StatusZone {
  return (
    z != null &&
    typeof z === "object" &&
    !Array.isArray(z) &&
    !(typeof Node !== "undefined" && z instanceof Node) &&
    "content" in z
  );
}

function Zone(props: {
  z: JSX.Element | StatusZone;
  k: string;
  align: "left" | "right";
  pad: number;
  open: Accessor<string | null>;
  setOpen: Setter<string | null>;
}): JSX.Element {
  const [h, setH] = createSignal(false);
  const spec = () => (isStatusZone(props.z) ? props.z : null);
  const on = () => props.open() === props.k;
  return (
    <Show
      when={spec()?.detail}
      fallback={
        <span style={sx({ display: "flex", alignItems: "center", gap: "6px", padding: `0 ${props.pad}px` })}>
          {spec() ? spec()?.content : (props.z as JSX.Element)}
        </span>
      }
    >
      <span style={sx({ position: "relative", display: "flex", alignItems: "center", padding: `0 ${props.pad - 5}px` })}>
        <span
          role="button"
          aria-haspopup="dialog"
          aria-expanded={on()}
          title={spec()?.title}
          // The press must not reach the window listener that closes the open zone.
          onMouseDown={stopAtSurface}
          onClick={() => props.setOpen(on() ? null : props.k)}
          onMouseEnter={() => setH(true)}
          onMouseLeave={() => setH(false)}
          style={sx({
            display: "flex",
            alignItems: "center",
            gap: "6px",
            height: "var(--key-status)",
            padding: "0 5px",
            borderRadius: "var(--radius)",
            cursor: "pointer",
            boxSizing: "border-box",
            border: `1px solid ${on() ? "rgba(0,0,0,0.6)" : "transparent"}`,
            background: on() ? "rgba(0,0,0,0.38)" : h() ? "#2f3338" : "transparent",
            boxShadow: on() ? "inset 0 1px 2px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.06)" : "none",
            color: on() || h() ? "var(--ink-value)" : "inherit",
          })}
        >
          {spec()?.content}
          <span style={sx({ fontSize: "7px", marginLeft: "-1px", color: on() ? "var(--accent)" : "var(--ink-dim)" })}>
            ▴
          </span>
        </span>
        <Show when={on()}>
          <div
            role="dialog"
            onMouseDown={stopAtSurface}
            style={sx({
              position: "absolute",
              bottom: "calc(100% + 5px)",
              [props.align]: `${props.pad - 5}px`,
              zIndex: "var(--z-sheet)",
              minWidth: "200px",
              borderRadius: "var(--radius)",
              background: "var(--surface-sheet)",
              backdropFilter: "var(--blur-sheet)",
              WebkitBackdropFilter: "var(--blur-sheet)",
              border: "1px solid #030405",
              boxShadow: "var(--shadow-sheet)",
              boxSizing: "border-box",
              whiteSpace: "normal",
              color: "var(--ink-row)",
              cursor: "default",
            })}
          >
            {spec()?.detail}
          </div>
        </Show>
      </span>
    </Show>
  );
}

export function StatusBar(rawProps: StatusBarProps): JSX.Element {
  const props = mergeProps(
    { toggles: [] as StatusToggle[], zones: [] as (JSX.Element | StatusZone)[], right: [] as (JSX.Element | StatusZone)[] },
    rawProps,
  );
  const [open, setOpen] = createSignal<string | null>(null);
  createEffect(() => {
    if (open() == null) return;
    const k = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(null);
    };
    const d = () => setOpen(null);
    window.addEventListener("keydown", k);
    window.addEventListener("mousedown", d);
    onCleanup(() => {
      window.removeEventListener("keydown", k);
      window.removeEventListener("mousedown", d);
    });
  });
  const key = (side: string, z: JSX.Element | StatusZone, i: number) =>
    `${side}:${isStatusZone(z) && z.id ? z.id : i}`;
  return (
    <div
      style={sx({
        position: "relative",
        display: "flex",
        alignItems: "center",
        height: "var(--h-statusbar)",
        padding: "0 6px",
        boxSizing: "border-box",
        background: "var(--surface-status)",
        borderTop: "1px solid #040506",
        boxShadow: "inset 0 1px 0 rgba(255,255,255,0.09)",
        fontFamily: "var(--font-mono)",
        fontSize: "10px",
        color: "var(--ink-muted)",
        whiteSpace: "nowrap",
      })}
    >
      <Show when={props.toggles.length}>
        <span style={sx({ display: "flex", gap: "2px", paddingRight: "9px" })}>
          <For each={props.toggles}>
            {(t) => <Toggle glyph={t.glyph} on={t.on} onClick={() => props.onToggle?.(t.id)} />}
          </For>
        </span>
      </Show>
      <For each={props.zones}>
        {(z, i) => (
          <>
            {i() || props.toggles.length ? <Div /> : null}
            <Zone z={z} k={key("l", z, i())} align="left" pad={11} open={open} setOpen={setOpen} />
          </>
        )}
      </For>
      <span style={sx({ marginLeft: "auto", display: "flex", alignItems: "center" })}>
        <For each={props.right}>
          {(z, i) => (
            <>
              {i() ? <Div /> : null}
              <Zone z={z} k={key("r", z, i())} align="right" pad={9} open={open} setOpen={setOpen} />
            </>
          )}
        </For>
      </span>
    </div>
  );
}
