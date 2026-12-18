// Port of components/mobile/AppBar.jsx (Forge DS snapshot 1797569150-6948).
//
// Touch top bar. Actions are cut into the bar, not set on it: full-height 44pt cells divided from
// the title by a carved seam. Raised plates that press flush with the bar floor — never through it. Menubar surface, carved centred title.

import { children, createMemo, createSignal, For, type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";

const INK: Record<string, string> = { accent: "var(--accent-tick)", danger: "oklch(0.72 0.15 var(--hue-danger))" };

export interface AppBarAction {
  id: string;
  /** Phosphor name ("plus", "magnifying-glass") or any node. */
  glyph: JSX.Element;
  /** Accessible label + tooltip. */
  label: string;
  onClick?: () => void;
  /** Glyph ink only — cells are never raised. */
  tone?: "default" | "accent" | "danger";
  held?: boolean;
  /** Corner marker, e.g. <StatusDot tone="waiting" size={6} />. */
  dot?: JSX.Element;
}

function Cell(props: { a: AppBarAction; side: "l" | "r" }): JSX.Element {
  const [p, setP] = createSignal(false);
  const down = () => p() || !!props.a.held;
  const seam = props.side === "l" ? "borderRight" : "borderLeft";
  return (
    <span
      role="button"
      aria-label={props.a.label}
      title={props.a.label}
      tabIndex={0}
      onClick={() => props.a.onClick?.()}
      onPointerDown={() => setP(true)}
      onPointerUp={() => setP(false)}
      onPointerLeave={() => setP(false)}
      onKeyDown={(e) => {
        if ((e.key === " " || e.key === "Enter") && props.a.onClick) {
          e.preventDefault();
          props.a.onClick();
        }
      }}
      style={sx({
        position: "relative",
        width: "48px",
        alignSelf: "stretch",
        flex: "none",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        cursor: "pointer",
        userSelect: "none",
        outline: "none",
        WebkitTapHighlightColor: "transparent",
        [seam]: "1px solid rgba(0,0,0,0.7)",
        boxShadow:
          (props.side === "l" ? "1px 0 0 rgba(255,255,255,0.05)" : "-1px 0 0 rgba(255,255,255,0.05)") +
          (down()
            ? ", inset 0 1px 2px rgba(0,0,0,0.35)"
            : ", inset 0 1px 0 rgba(255,255,255,0.1), inset 0 -1px 0 rgba(0,0,0,0.35)"),
        background: down() ? "rgba(0,0,0,0.12)" : "var(--surface-dock-header)",
        fontSize: "19px",
        paddingTop: down() ? "1px" : 0,
        color: (props.a.tone && INK[props.a.tone]) || (down() ? "var(--ink-value)" : "var(--ink-icon)"),
        textShadow: "var(--carve)",
      })}
    >
      {renderGlyph(props.a.glyph, "20px")}
      {props.a.dot ? (
        <span style={sx({ position: "absolute", top: "9px", right: "10px", display: "flex" })}>{props.a.dot}</span>
      ) : null}
    </span>
  );
}

/** Touch top app bar (a.k.a. navigation bar, header, title bar). 48pt row + safeTop inset; centred carved title; actions are full-height 48pt cells cut into the bar (seam-divided, sink when pressed). Mobile stand-in for MenuBar / dock header. */
export interface AppBarProps {
  title: JSX.Element;
  /** Mono line under the title — host, branch, count. */
  subtitle?: JSX.Element;
  /** Beside the title, e.g. a connection StatusDot. */
  status?: JSX.Element;
  leading?: AppBarAction[];
  trailing?: AppBarAction[];
  /** OS status-bar / notch inset in pt. Default 0 — pass the platform safe-area top. */
  safeTop?: number;
}

export function AppBar(rawProps: AppBarProps): JSX.Element {
  const props = mergeProps({ safeTop: 0 }, rawProps);
  // Memos, so an inline array literal (and the elements in it) is built once per change.
  const leading = createMemo(() => props.leading ?? []);
  const trailing = createMemo(() => props.trailing ?? []);
  const status = children(() => props.status);
  const subtitle = children(() => props.subtitle);
  const side = () => `${Math.max(leading().length, trailing().length) * 48}px`;
  return (
    <div
      style={sx({
        flex: "none",
        background: "var(--surface-menubar)",
        borderBottom: "1px solid #040506",
        boxShadow: "inset 0 -1px 0 rgba(255,255,255,0.05), var(--cast-down)",
        position: "relative",
        zIndex: 2,
      })}
    >
      {props.safeTop ? <div style={sx({ height: `${props.safeTop}px`, background: "var(--surface-app)" })} /> : null}
      <div
        style={sx({
          height: "48px",
          display: "flex",
          alignItems: "stretch",
          borderTop: props.safeTop ? "1px solid #040506" : "none",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.07)",
          boxSizing: "border-box",
        })}
      >
        <div style={sx({ width: side(), display: "flex", flex: "none" })}>
          <For each={leading()}>{(a) => <Cell a={a} side="l" />}</For>
        </div>
        <div
          style={sx({
            flex: 1,
            minWidth: 0,
            display: "flex",
            flexDirection: "column",
            alignItems: "center",
            justifyContent: "center",
            gap: "1px",
            padding: "0 8px",
          })}
        >
          <div style={sx({ display: "flex", alignItems: "center", gap: "7px", maxWidth: "100%" })}>
            {status() ? <span style={sx({ display: "flex", flex: "none" })}>{status()}</span> : null}
            <span
              style={sx({
                fontSize: "16px",
                fontWeight: 600,
                color: "var(--ink-value)",
                textShadow: "var(--carve)",
                whiteSpace: "nowrap",
                overflow: "hidden",
                textOverflow: "ellipsis",
              })}
            >
              {props.title}
            </span>
          </div>
          {subtitle() ? (
            <span
              style={sx({
                fontFamily: "var(--font-mono)",
                fontSize: "11px",
                color: "var(--ink-caption)",
                whiteSpace: "nowrap",
                overflow: "hidden",
                textOverflow: "ellipsis",
                maxWidth: "100%",
              })}
            >
              {subtitle()}
            </span>
          ) : null}
        </div>
        <div style={sx({ width: side(), display: "flex", justifyContent: "flex-end", flex: "none" })}>
          <For each={trailing()}>{(a) => <Cell a={a} side="r" />}</For>
        </div>
      </div>
    </div>
  );
}
