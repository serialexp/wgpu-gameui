// Port of components/mobile/ListRow.jsx (Forge DS snapshot 1797569150-6948).
//
// Touch list row. 44pt single-line, 60pt with a subtitle. Rows are flat on the list floor — they
// darken while pressed, never raise. Leading slot is 22px (Thumb, StatusDot, swatch, glyph); meta is mono.
//
// Additions to upstream (docs/design/forge-web.md, Phase 4): `checked` makes the row a switch (the
// row is the control; draw its Switch with `mark`, so there is one switch role, not two), `pressed`
// a toggle, `hint` a tooltip, and a keyboard focus ring.

import { children, createSignal, type JSX } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";
import { ringStyle, useFocusRing } from "../layout/focus.ts";

const TRAIL: Record<string, string> = { chevron: "caret-right", check: "check" };

/** Touch list row (a.k.a. cell, table row, list item). 44pt single-line, 60pt with subtitle; flat on the list floor, darkens while pressed. Use inside ListSection. */
export interface ListRowProps {
  title: JSX.Element;
  /** Second line — owner · provider · model. Makes the row 60pt and the title semibold. */
  subtitle?: JSX.Element;
  /** 22px slot: <Thumb size={22} name|color />, or a Phosphor name ("folder-open"). */
  leading?: JSX.Element;
  /** 10px slot left of everything, e.g. <StatusDot tone="running" size={8} />. Pass null to keep the column empty so titles align. */
  status?: JSX.Element;
  /** Beside the title, e.g. a DEFAULT Badge. */
  badge?: JSX.Element;
  /** Right-aligned mono — time, model, count. */
  meta?: JSX.Element;
  metaTone?: "default" | "warn" | "accent";
  /** "chevron" pushes a step, "check" marks the current pick, or any node. */
  trailing?: "chevron" | "check" | JSX.Element;
  selected?: boolean;
  disabled?: boolean;
  /** Set, the row is a switch (role="switch", aria-checked): a tap anywhere flips it. Pair it with
   *  trailing={<Switch on={…} mark />}, which draws the switch without a role of its own. */
  checked?: boolean;
  /** Set, the row is a toggle button (aria-pressed). */
  pressed?: boolean;
  /** Tooltip, e.g. why a row is disabled. */
  hint?: string;
  onClick?: () => void;
  /** Override min height in pt. */
  height?: number;
}

export function ListRow(props: ListRowProps): JSX.Element {
  const [p, setP] = createSignal(false);
  const [ring, focus] = useFocusRing();
  const live = () => !!props.onClick && !props.disabled;
  const role = () => (live() ? (props.checked !== undefined ? "switch" : "button") : undefined);
  const subtitle = children(() => props.subtitle);
  const leading = children(() => props.leading);
  const status = children(() => props.status);
  const badge = children(() => props.badge);
  const meta = children(() => props.meta);
  const trailing = children(() => props.trailing);
  const t = () => {
    const tr = trailing();
    if (typeof tr === "string" && TRAIL[tr]) {
      return (
        <span style={sx({ display: "flex", color: tr === "check" ? "var(--accent-tick)" : "var(--ink-caption)" })}>
          {renderGlyph(TRAIL[tr], tr === "check" ? "18px" : "16px")}
        </span>
      );
    }
    return tr;
  };
  return (
    <div
      role={role()}
      aria-selected={props.selected || undefined}
      aria-disabled={props.disabled || undefined}
      aria-checked={role() === "switch" ? !!props.checked : undefined}
      aria-pressed={live() && props.pressed !== undefined ? props.pressed : undefined}
      title={props.hint}
      tabIndex={live() ? 0 : undefined}
      onFocus={focus.onFocus}
      onBlur={focus.onBlur}
      onClick={() => live() && props.onClick?.()}
      onKeyDown={(e) => {
        if (live() && (e.key === "Enter" || e.key === " ")) {
          e.preventDefault();
          props.onClick?.();
        }
      }}
      onPointerDown={() => live() && setP(true)}
      onPointerUp={() => setP(false)}
      onPointerLeave={() => setP(false)}
      style={sx(
        {
          minHeight: `${props.height || (subtitle() ? 60 : 44)}px`,
          display: "flex",
          alignItems: "center",
          gap: "12px",
          padding: "8px 16px",
          boxSizing: "border-box",
          cursor: live() ? "pointer" : "default",
          userSelect: "none",
          WebkitTapHighlightColor: "transparent",
          opacity: props.disabled ? 0.45 : 1,
          background: p() ? "rgba(0,0,0,0.28)" : props.selected ? "rgba(70,194,209,0.07)" : "transparent",
          borderBottom: "1px solid rgba(0,0,0,0.6)",
          boxShadow: "0 1px 0 rgba(255,255,255,0.03)",
        },
        ringStyle(ring(), "inset"),
      )}
    >
      {status() !== undefined ? (
        <span style={sx({ width: "10px", flex: "none", display: "flex", justifyContent: "center" })}>{status()}</span>
      ) : null}
      {leading() ? (
        <span
          style={sx({
            width: "22px",
            flex: "none",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            color: "var(--ink-icon)",
          })}
        >
          {renderGlyph(leading(), "18px")}
        </span>
      ) : null}
      <div style={sx({ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: "3px" })}>
        <span style={sx({ display: "flex", alignItems: "center", gap: "8px", minWidth: 0 })}>
          <span
            style={sx({
              fontSize: "15px",
              fontWeight: subtitle() ? 600 : 400,
              color: props.selected ? "var(--accent-tick)" : "var(--ink-value)",
              whiteSpace: "nowrap",
              overflow: "hidden",
              textOverflow: "ellipsis",
              minWidth: 0,
            })}
          >
            {props.title}
          </span>
          {badge() ? <span style={sx({ flex: "none", display: "flex" })}>{badge()}</span> : null}
        </span>
        {subtitle() ? (
          <span
            style={sx({
              fontSize: "12px",
              color: "var(--ink-caption)",
              whiteSpace: "nowrap",
              overflow: "hidden",
              textOverflow: "ellipsis",
            })}
          >
            {subtitle()}
          </span>
        ) : null}
      </div>
      {meta() != null ? (
        <span
          style={sx({
            flex: "none",
            fontFamily: "var(--font-mono)",
            fontSize: "12px",
            whiteSpace: "nowrap",
            color:
              props.metaTone === "warn"
                ? "var(--warn-text, oklch(0.8 0.13 var(--hue-warn, 80)))"
                : props.metaTone === "accent"
                  ? "var(--accent-tick)"
                  : "var(--ink-caption)",
          })}
        >
          {meta()}
        </span>
      ) : null}
      {t() ? <span style={sx({ flex: "none", display: "flex", alignItems: "center" })}>{t()}</span> : null}
    </div>
  );
}
