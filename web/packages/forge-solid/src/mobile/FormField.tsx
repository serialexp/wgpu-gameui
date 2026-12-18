// Port of components/mobile/FormField.jsx (Forge DS snapshot 1797569150-6948).
//
// Touch form field. Stacked: label over a full-width control, help under it. Inline: label (and help)
// left, a compact control (Switch, short Dropdown) right. Fields sit flat on the pane floor with
// the same seam as ListRow, so a ListSection of FormFields reads as one grouped list.

import { children, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** Touch form field (a.k.a. form row, labelled input). Stacked label → control → help; or inline for Switch / compact controls. Group them in ListSection variant="caption". */
export interface FormFieldProps {
  label: JSX.Element;
  /** Under the control (stacked) or under the label (inline). */
  help?: JSX.Element;
  /** Replaces help, danger ink. Also set the control's invalid. */
  error?: JSX.Element;
  /** Label left, control right. For Switch, Checkbox, short Dropdown. Default false. */
  inline?: boolean;
  /** Mono value right of the label, e.g. "hue 22°". */
  readout?: JSX.Element;
  /** The control: TextField, Dropdown, Switch, swatches… */
  children?: JSX.Element;
}

export function FormField(rawProps: FormFieldProps): JSX.Element {
  const props = mergeProps({ inline: false }, rawProps);
  const help = children(() => props.help);
  const error = children(() => props.error);
  const readout = children(() => props.readout);
  const lab = () => (
    <span
      style={sx({
        display: "flex",
        alignItems: "baseline",
        gap: "8px",
        fontSize: "14px",
        fontWeight: 500,
        color: "var(--ink-row)",
      })}
    >
      {props.label}
      {readout() != null ? (
        <span
          style={sx({
            marginLeft: "auto",
            fontFamily: "var(--font-mono)",
            fontSize: "12px",
            fontWeight: 400,
            color: "var(--ink-caption)",
          })}
        >
          {readout()}
        </span>
      ) : null}
    </span>
  );
  const sub = () =>
    error() ? (
      <span style={sx({ fontSize: "12.5px", lineHeight: 1.4, color: "var(--danger-text, oklch(0.75 0.14 25))" })}>
        {error()}
      </span>
    ) : help() ? (
      <span style={sx({ fontSize: "12.5px", lineHeight: 1.4, color: "var(--ink-caption)", textWrap: "pretty" })}>
        {help()}
      </span>
    ) : null;
  return (
    <div
      style={sx({
        display: "flex",
        flexDirection: props.inline ? "row" : "column",
        alignItems: props.inline ? "center" : "stretch",
        gap: props.inline ? "16px" : "6px",
        minHeight: "44px",
        padding: "10px 16px",
        boxSizing: "border-box",
        borderBottom: "1px solid rgba(0,0,0,0.6)",
        boxShadow: "0 1px 0 rgba(255,255,255,0.03)",
      })}
    >
      <Show
        when={props.inline}
        fallback={
          <>
            {lab()}
            <div style={sx({ display: "flex", flexDirection: "column" })}>{props.children}</div>
            {sub()}
          </>
        }
      >
        <div style={sx({ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: "4px" })}>
          {lab()}
          {sub()}
        </div>
        <div style={sx({ flex: "none", display: "flex", alignItems: "center" })}>{props.children}</div>
      </Show>
    </div>
  );
}
