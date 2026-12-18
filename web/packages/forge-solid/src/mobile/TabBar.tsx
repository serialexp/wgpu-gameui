// Port of components/mobile/TabBar.jsx (Forge DS snapshot 1797569150-6948).
//
// Touch bottom bar made of keys: N tabs = N full-width 52pt keys that ARE the bar, joined by 1px seams.
// Below them, the home-indicator inset is dead space: a plain dark strip under a seam.
// The bar floats over content, so nothing may sink below it: idle tabs are raised plates on the
// bar; the active (or pressed) tab drops flush with the bar floor — down, but never through.
//
// Rail: the same keys stacked down the left edge (tablet landscape / split view), full height;
// keys stack from the top under the status-bar inset, the rest of the rail is bar floor.
//
// Additions to upstream (docs/design/forge-web.md, Phase 4): the arrow keys, Home and End move the
// focus along the tabs (only the open tab is in the Tab order, so without them the others were out
// of a keyboard's reach), a focused tab shows the focus ring, and the safe insets take a CSS length
// as well as a number. Tabs are kept by position, so a tab list rebuilt with a new badge updates
// its keys in place instead of remounting them.

import { createMemo, createSignal, Index, type JSX, mergeProps, Show } from "solid-js";
import { CountBubble } from "../data/CountBubble.tsx";
import { sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";
import { ringStyle, useFocusRing } from "../layout/focus.ts";

export interface TabBarTab {
  id: string;
  label: string;
  glyph: JSX.Element;
  /** CountBubble on the glyph. */
  badge?: number | string;
}

/** Touch bottom tab bar (a.k.a. bottom navigation, tab bar, dock). The bar IS the keys: N full-width 52pt keys joined by seams; the safeBottom inset below is a dead strip under a seam. Idle keys raised on the bar; active key pressed flush with the bar floor (never below — the bar floats over content), accent ink. 3–5 tabs. */
export interface TabBarProps {
  tabs: TabBarTab[];
  value: string;
  onChange?: (id: string) => void;
  /** Home-indicator inset: pt, or a CSS length such as "env(safe-area-inset-bottom, 0px)". Default 0. */
  safeBottom?: number | string;
  /** "rail": keys stacked down the left edge for tablet landscape / split view. Default "bar". */
  orientation?: "bar" | "rail";
  /** Rail only: status-bar inset above the first key, pt or a CSS length. */
  safeTop?: number | string;
  /** Rail only, px. Default 76. */
  width?: number;
}

function Tab(props: { t: TabBarTab; on: boolean; onPick: () => void; first: boolean; rail: boolean }): JSX.Element {
  const [p, setP] = createSignal(false);
  const [ring, focus] = useFocusRing();
  const down = () => props.on || p();
  return (
    <span
      role="tab"
      aria-selected={props.on}
      aria-label={props.t.label}
      tabIndex={props.on ? 0 : -1}
      onFocus={focus.onFocus}
      onBlur={focus.onBlur}
      onPointerDown={() => setP(true)}
      onPointerUp={() => setP(false)}
      onPointerLeave={() => setP(false)}
      onClick={() => props.onPick()}
      onKeyDown={(e) => {
        if (e.key === " " || e.key === "Enter") {
          e.preventDefault();
          props.onPick();
        }
      }}
      style={sx(
        {
          flex: props.rail ? "none" : 1,
          height: props.rail ? "64px" : undefined,
          minWidth: "44px",
          display: "flex",
          flexDirection: "column",
          alignItems: "center",
          justifyContent: "center",
          paddingTop: down() ? "1px" : 0,
          gap: "4px",
          boxSizing: "border-box",
          cursor: "pointer",
          userSelect: "none",
          WebkitTapHighlightColor: "transparent",
          borderLeft: props.first || props.rail ? "none" : "1px solid #040506",
          borderBottom: props.rail ? "1px solid #040506" : "none",
          background: down() ? "transparent" : "var(--surface-dock-header)",
          boxShadow: down()
            ? "inset 0 1px 2px rgba(0,0,0,0.35)"
            : "inset 0 1px 0 rgba(255,255,255,0.1), inset 0 -1px 0 rgba(0,0,0,0.35)",
        },
        ringStyle(ring(), "inset"),
      )}
    >
      <span
        style={sx({
          position: "relative",
          height: "22px",
          display: "flex",
          alignItems: "center",
          fontSize: "18px",
          color: props.on ? "var(--accent-tick)" : "var(--ink-icon)",
          textShadow: "var(--carve)",
        })}
      >
        {renderGlyph(props.t.glyph, "22px")}
        {props.t.badge != null ? (
          <span style={sx({ position: "absolute", top: "-5px", left: "100%", marginLeft: "-4px" })}>
            <CountBubble count={props.t.badge} />
          </span>
        ) : null}
      </span>
      <span
        style={sx({
          fontSize: "10.5px",
          fontWeight: 600,
          color: props.on ? "var(--accent-tick)" : "var(--ink-caption)",
          textShadow: "var(--carve)",
          whiteSpace: "nowrap",
        })}
      >
        {props.t.label}
      </span>
    </span>
  );
}

/** Moves the focus along the tabs: the arrows along the bar (or rail) wrap round, Home and End go to the ends. */
function moveFocus(e: KeyboardEvent & { currentTarget: HTMLElement }, vertical: boolean): void {
  const next = vertical ? "ArrowDown" : "ArrowRight";
  const prev = vertical ? "ArrowUp" : "ArrowLeft";
  if (e.key !== next && e.key !== prev && e.key !== "Home" && e.key !== "End") return;
  const all = [...e.currentTarget.querySelectorAll<HTMLElement>('[role="tab"]')];
  if (!all.length) return;
  const at = all.indexOf(e.target as HTMLElement);
  const to =
    e.key === "Home"
      ? 0
      : e.key === "End"
        ? all.length - 1
        : e.key === next
          ? (at + 1) % all.length
          : (at - 1 + all.length) % all.length;
  e.preventDefault();
  all[to].focus();
}
const barKeys = (e: KeyboardEvent & { currentTarget: HTMLElement }) => moveFocus(e, false);
const railKeys = (e: KeyboardEvent & { currentTarget: HTMLElement }) => moveFocus(e, true);

/** A safe inset as a CSS length, less the 1px seam drawn above it. */
function strip(v: number | string): string {
  return typeof v === "number" ? `${v - 1}px` : `max(0px, calc(${v} - 1px))`;
}

export function TabBar(rawProps: TabBarProps): JSX.Element {
  const props = mergeProps(
    { safeBottom: 0 as number | string, orientation: "bar" as const, safeTop: 0 as number | string, width: 76 },
    rawProps,
  );
  const tabs = createMemo(() => props.tabs ?? []);
  const rail = () => props.orientation === "rail";
  const keys = () => (
    <Index each={tabs()}>
      {(t, i) => (
        <Tab t={t()} first={i === 0} rail={rail()} on={t().id === props.value} onPick={() => props.onChange?.(t().id)} />
      )}
    </Index>
  );
  return (
    <Show
      when={rail()}
      fallback={
        <div
          style={sx({
            flex: "none",
            borderTop: "1px solid #040506",
            boxShadow: "var(--cast-up)",
            position: "relative",
            zIndex: 2,
            background: "var(--surface-status-opaque)",
          })}
        >
          <div role="tablist" onKeyDown={barKeys} style={sx({ display: "flex", height: "52px" })}>
            {keys()}
          </div>
          {props.safeBottom ? (
            <div
              style={sx({
                height: strip(props.safeBottom),
                borderTop: "1px solid #040506",
                boxShadow: "inset 0 1px 0 rgba(255,255,255,0.04)",
                background: "var(--surface-app)",
              })}
            />
          ) : null}
        </div>
      }
    >
      <div
        style={sx({
          flex: "none",
          width: `${props.width}px`,
          display: "flex",
          flexDirection: "column",
          borderRight: "1px solid #040506",
          boxShadow: "6px 0 14px -6px rgba(0,0,0,0.55)",
          position: "relative",
          zIndex: 3,
          background: "var(--surface-status-opaque)",
        })}
      >
        {props.safeTop ? (
          <div
            style={sx({
              height: typeof props.safeTop === "number" ? `${props.safeTop}px` : props.safeTop,
              flex: "none",
              borderBottom: "1px solid #040506",
              background: "var(--surface-app)",
            })}
          />
        ) : null}
        <div
          role="tablist"
          aria-orientation="vertical"
          onKeyDown={railKeys}
          style={sx({ display: "flex", flexDirection: "column" })}
        >
          {keys()}
        </div>
      </div>
    </Show>
  );
}
