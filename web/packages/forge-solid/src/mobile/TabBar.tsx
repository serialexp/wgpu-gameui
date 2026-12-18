// Port of components/mobile/TabBar.jsx (Forge DS snapshot 1797569150-6948).
//
// Touch bottom bar made of keys: N tabs = N full-width 52pt keys that ARE the bar, joined by 1px seams.
// Below them, the home-indicator inset is dead space: a plain dark strip under a seam.
// The bar floats over content, so nothing may sink below it: idle tabs are raised plates on the
// bar; the active (or pressed) tab drops flush with the bar floor — down, but never through.
//
// Rail: the same keys stacked down the left edge (tablet landscape / split view), full height;
// keys stack from the top under the status-bar inset, the rest of the rail is bar floor.

import { createMemo, createSignal, For, type JSX, mergeProps, Show } from "solid-js";
import { CountBubble } from "../data/CountBubble.tsx";
import { sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";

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
  /** Home-indicator inset in pt. Default 0 — pass the platform safe-area bottom. */
  safeBottom?: number;
  /** "rail": keys stacked down the left edge for tablet landscape / split view. Default "bar". */
  orientation?: "bar" | "rail";
  /** Rail only: status-bar inset above the first key. */
  safeTop?: number;
  /** Rail only, px. Default 76. */
  width?: number;
}

function Tab(props: { t: TabBarTab; on: boolean; onPick: () => void; first: boolean; rail: boolean }): JSX.Element {
  const [p, setP] = createSignal(false);
  const down = () => props.on || p();
  return (
    <span
      role="tab"
      aria-selected={props.on}
      aria-label={props.t.label}
      tabIndex={props.on ? 0 : -1}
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
      style={sx({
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
        outline: "none",
        borderLeft: props.first || props.rail ? "none" : "1px solid #040506",
        borderBottom: props.rail ? "1px solid #040506" : "none",
        background: down() ? "transparent" : "var(--surface-dock-header)",
        boxShadow: down()
          ? "inset 0 1px 2px rgba(0,0,0,0.35)"
          : "inset 0 1px 0 rgba(255,255,255,0.1), inset 0 -1px 0 rgba(0,0,0,0.35)",
      })}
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

export function TabBar(rawProps: TabBarProps): JSX.Element {
  const props = mergeProps({ safeBottom: 0, orientation: "bar" as const, safeTop: 0, width: 76 }, rawProps);
  const tabs = createMemo(() => props.tabs ?? []);
  const rail = () => props.orientation === "rail";
  const keys = () => (
    <For each={tabs()}>
      {(t, i) => (
        <Tab t={t} first={i() === 0} rail={rail()} on={t.id === props.value} onPick={() => props.onChange?.(t.id)} />
      )}
    </For>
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
          <div role="tablist" style={sx({ display: "flex", height: "52px" })}>
            {keys()}
          </div>
          {props.safeBottom ? (
            <div
              style={sx({
                height: `${props.safeBottom - 1}px`,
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
              height: `${props.safeTop}px`,
              flex: "none",
              borderBottom: "1px solid #040506",
              background: "var(--surface-app)",
            })}
          />
        ) : null}
        <div role="tablist" aria-orientation="vertical" style={sx({ display: "flex", flexDirection: "column" })}>
          {keys()}
        </div>
      </div>
    </Show>
  );
}
