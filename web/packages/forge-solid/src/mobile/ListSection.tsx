// Port of components/mobile/ListSection.jsx (Forge DS snapshot 1797569150-6948).
//
// Touch list group. "bar": 44pt opaque header that sticks while its rows scroll under it — it must be
// opaque. "caption": the 28px mono caps header (10px above) used in Settings and sheets. Both take an
// action slot on the right. Optional fold row at the end ("▸ 4 older").
//
// Addition to upstream (docs/design/forge-web.md, Phase 4): the group is labelled by its title.

import { children, createUniqueId, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";

export interface ListSectionFold {
  count: number;
  open?: boolean;
  onToggle?: () => void;
  label?: JSX.Element;
  openLabel?: JSX.Element;
}

/** Touch list group (a.k.a. section, grouped list). Header + ListRows + optional fold row. */
export interface ListSectionProps {
  title: JSX.Element;
  /** bar: mono path beside the title. caption: helper text on the right. */
  caption?: JSX.Element;
  /** e.g. <Thumb size={22} name="gothab" />. */
  leading?: JSX.Element;
  count?: JSX.Element;
  /** Right-aligned keys — e.g. a ghost <Key size={32}> “+” to create in this group. Gets ≥6pt clear in a 44pt bar. */
  action?: JSX.Element;
  /** bar: 44pt opaque sticky project/group header. caption: 28px mono caps header with 10px above (Settings, sheets). Default "bar". */
  variant?: "bar" | "caption";
  /** bar only. Default true. */
  sticky?: boolean;
  /** Fold row after the rows. Hidden when count is 0. */
  fold?: ListSectionFold;
  children?: JSX.Element;
}

const MONO_CAPS = { fontFamily: "var(--font-mono)", letterSpacing: "var(--track-caption)", textTransform: "uppercase" };

export function ListSection(rawProps: ListSectionProps): JSX.Element {
  const props = mergeProps({ variant: "bar" as const, sticky: true }, rawProps);
  const titleId = createUniqueId();
  const caption = children(() => props.caption);
  const leading = children(() => props.leading);
  const count = children(() => props.count);
  const lead = () => (leading() ? <span style={sx({ flex: "none", display: "flex" })}>{leading()}</span> : null);
  const bar = () => (
    <div
      style={sx({
        position: props.sticky ? "sticky" : "relative",
        top: 0,
        zIndex: 1,
        height: "44px",
        flex: "none",
        display: "flex",
        alignItems: "center",
        gap: "10px",
        padding: "0 8px 0 16px",
        boxSizing: "border-box",
        background: "var(--surface-dock-header-opaque)",
        borderTop: "1px solid rgba(0,0,0,0.6)",
        borderBottom: "1px solid rgba(0,0,0,0.6)",
        boxShadow: "inset 0 1px 0 rgba(255,255,255,0.06), 0 1px 0 rgba(255,255,255,0.03)",
      })}
    >
      {lead()}
      <span
        style={sx({
          ...MONO_CAPS,
          flex: "none",
          fontSize: "12px",
          fontWeight: 600,
          color: "var(--ink-glyph)",
          textShadow: "var(--carve)",
        })}
        id={titleId}
      >
        {props.title}
      </span>
      {caption() ? (
        <span
          style={sx({
            fontFamily: "var(--font-mono)",
            fontSize: "11px",
            color: "var(--ink-caption)",
            minWidth: 0,
            overflow: "hidden",
            textOverflow: "ellipsis",
            whiteSpace: "nowrap",
          })}
        >
          {caption()}
        </span>
      ) : null}
      <span style={sx({ marginLeft: "auto", display: "flex", alignItems: "center", gap: "8px", flex: "none" })}>
        {count() != null ? (
          <span style={sx({ fontFamily: "var(--font-mono)", fontSize: "11px", color: "var(--ink-caption)" })}>
            {count()}
          </span>
        ) : null}
        {props.action}
      </span>
    </div>
  );
  const cap = () => (
    <div
      style={sx({
        height: "28px",
        marginTop: "10px",
        flex: "none",
        display: "flex",
        alignItems: "center",
        gap: "8px",
        padding: "0 16px",
        boxSizing: "border-box",
      })}
    >
      {lead()}
      <span id={titleId} style={sx({ ...MONO_CAPS, fontSize: "11px", color: "var(--ink-caption)", whiteSpace: "nowrap" })}>
        {props.title}
      </span>
      <span
        style={sx({
          marginLeft: "auto",
          display: "flex",
          alignItems: "center",
          gap: "8px",
          fontSize: "12px",
          color: "var(--ink-caption)",
        })}
      >
        {caption() ? <span>{caption()}</span> : null}
        {count() != null ? <span style={{ "font-family": "var(--font-mono)" }}>{count()}</span> : null}
        {props.action}
      </span>
    </div>
  );
  return (
    <div role="group" aria-labelledby={titleId} style={sx({ display: "flex", flexDirection: "column" })}>
      <Show when={props.variant === "bar"} fallback={cap()}>
        {bar()}
      </Show>
      {props.children}
      <Show when={props.fold?.count}>
        <div
          role="button"
          tabIndex={0}
          aria-expanded={!!props.fold?.open}
          onClick={() => props.fold?.onToggle?.()}
          onKeyDown={(e) => {
            if ((e.key === "Enter" || e.key === " ") && props.fold?.onToggle) {
              e.preventDefault();
              props.fold.onToggle();
            }
          }}
          style={sx({
            height: "44px",
            display: "flex",
            alignItems: "center",
            gap: "6px",
            paddingLeft: "38px",
            fontSize: "13px",
            color: "var(--ink-caption)",
            cursor: "pointer",
            userSelect: "none",
            outline: "none",
            WebkitTapHighlightColor: "transparent",
            borderBottom: "1px solid rgba(0,0,0,0.6)",
            boxShadow: "0 1px 0 rgba(255,255,255,0.03)",
          })}
        >
          <span style={{ "font-size": "9px" }}>{props.fold?.open ? "▾" : "▸"}</span>
          {props.fold?.open ? props.fold.openLabel || "Hide older" : props.fold?.label || `${props.fold?.count} older`}
        </div>
      </Show>
    </div>
  );
}
