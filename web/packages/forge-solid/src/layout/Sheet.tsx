// Port of components/layout/Sheet.jsx (Forge DS snapshot 1797569150-6948).
//
// Static raised surface: title + description header, free body, status-gradient footer.
// Lives in page flow — no backdrop, no focus trap, no drag. Modal is Sheet + backdrop + trap.
// onSubmit: Enter in a single-line input calls it (the primary action's handler).

import { children, createUniqueId, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { StatusIcon, type StatusTone } from "../feedback/StatusIcon.tsx";

/** Static raised surface — Modal's chrome without backdrop, trap or drag. For sign-in, first-run, empty-state and landing screens. */
export interface SheetProps {
  title?: JSX.Element;
  /** Glyph-ink lede under the title. */
  description?: JSX.Element;
  /** Body — fields, lists, anything. Stacked with a 10px gap. */
  children?: JSX.Element;
  /** Footer keys, right-aligned. Order: secondary … primary last. */
  actions?: JSX.Element;
  /** Footer left side — links, version, status. */
  meta?: JSX.Element;
  /** px number or CSS length. Default 340. */
  width?: number | string;
  /** StatusIcon beside the title. */
  tone?: StatusTone;
  /** Custom mark instead of the tone glyph (e.g. a Thumb or logo). */
  icon?: JSX.Element;
  /** Fill the parent and position the sheet in it (scrolls if taller). Default false — sheet sits inline. */
  center?: boolean;
  /** With center: vertical placement. Default "center". */
  align?: "center" | "start";
  /** Enter in a single-line input calls this. Pass the primary action's handler. */
  onSubmit?: () => void;
  /** Advanced — used by Modal to layer behaviour on the surface. A ref callback. */
  surfaceRef?: (el: HTMLDivElement) => void;
  /** Defaults to "form" with onSubmit, else "region". */
  role?: JSX.HTMLAttributes<HTMLDivElement>["role"];
  labelId?: string;
  /** Runs after every key handler inside the surface; `stopAtSurface(e)` keeps the key from outer listeners. */
  onKeyDown?: (e: KeyboardEvent) => void;
  /** Runs after every press handler inside the surface; `stopAtSurface(e)` keeps the press from outer listeners. */
  onMouseDown?: (e: MouseEvent) => void;
  surfaceProps?: JSX.HTMLAttributes<HTMLDivElement>;
}

const TYPING = /^(checkbox|radio|button|submit)$/;

export function Sheet(rawProps: SheetProps): JSX.Element {
  const props = mergeProps({ width: 340 as number | string, center: false, align: "center" as const }, rawProps);
  const own = createUniqueId();
  const id = () => props.labelId || own;
  const title = children(() => props.title);
  const description = children(() => props.description);
  const body = children(() => props.children);
  const actions = children(() => props.actions);
  const meta = children(() => props.meta);
  const icon = children(() => props.icon);
  const hasHeader = () => title() != null || description() != null;
  const key = (e: KeyboardEvent) => {
    props.onKeyDown?.(e);
    if (e.defaultPrevented || !props.onSubmit || e.key !== "Enter" || e.shiftKey || e.altKey) return;
    const t = e.target as HTMLInputElement;
    if (t.tagName === "INPUT" && !TYPING.test(t.type)) {
      e.preventDefault();
      props.onSubmit();
    }
  };
  const surface = (
    <div
      ref={(el) => props.surfaceRef?.(el)}
      role={props.role || (props.onSubmit ? "form" : "region")}
      aria-labelledby={title() != null ? `${id()}-t` : undefined}
      tabIndex={-1}
      onKeyDown={key}
      onMouseDown={(e) => props.onMouseDown?.(e)}
      {...props.surfaceProps}
      style={sx({
        width: typeof props.width === "number" ? `${props.width}px` : props.width,
        maxWidth: "100%",
        display: "flex",
        flexDirection: "column",
        borderRadius: "var(--radius-panel)",
        background: "var(--surface-dialog)",
        outline: "none",
        backdropFilter: "blur(18px)",
        border: "1px solid var(--edge-sheet)",
        boxShadow: "var(--shadow-sheet)",
      })}
    >
      <Show when={hasHeader()}>
        <div style={sx({ display: "flex", gap: "11px", padding: "12px 14px 12px" })}>
          <Show when={icon() || props.tone}>
            <span style={sx({ flex: "none", paddingTop: "1px" })}>
              {icon() || <StatusIcon tone={props.tone} />}
            </span>
          </Show>
          <div style={sx({ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: "6px" })}>
            <Show when={title() != null}>
              <div id={`${id()}-t`} style={sx({ fontSize: "12.5px", fontWeight: 600, color: "var(--ink-value)" })}>
                {title()}
              </div>
            </Show>
            <Show when={description() != null}>
              <div style={sx({ fontSize: "11.5px", lineHeight: 1.55, color: "var(--ink-glyph)", textWrap: "pretty" })}>
                {description()}
              </div>
            </Show>
          </div>
        </div>
      </Show>
      <Show when={body() != null}>
        <div
          style={sx({
            display: "flex",
            flexDirection: "column",
            gap: "10px",
            padding: hasHeader() ? "0 14px 14px" : "14px",
          })}
        >
          {body()}
        </div>
      </Show>
      <Show when={actions() || meta()}>
        <div
          style={sx({
            display: "flex",
            gap: "6px",
            alignItems: "center",
            padding: "9px 12px",
            background: "var(--surface-status-opaque)",
            borderTop: "1px solid var(--rule)",
          })}
        >
          <Show when={meta()} fallback={<div style={{ flex: 1 }} />}>
            <div
              style={sx({
                flex: 1,
                minWidth: 0,
                fontSize: "11px",
                color: "var(--ink-muted)",
                display: "flex",
                alignItems: "center",
                gap: "6px",
              })}
            >
              {meta()}
            </div>
          </Show>
          {actions()}
        </div>
      </Show>
    </div>
  );
  return (
    <Show when={props.center} fallback={surface}>
      <div
        style={sx({
          width: "100%",
          height: "100%",
          minHeight: 0,
          boxSizing: "border-box",
          padding: "24px 12px",
          overflow: "auto",
          display: "flex",
          justifyContent: "center",
          alignItems: props.align === "start" ? "flex-start" : "center",
        })}
      >
        {surface}
      </div>
    </Show>
  );
}
