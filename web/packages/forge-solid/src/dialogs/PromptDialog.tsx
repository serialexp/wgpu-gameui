// Port of components/dialogs/PromptDialog.jsx (Forge DS snapshot 1797569150-6948).
//
// One text value. Field is focused with its text selected; Enter submits when valid, Esc cancels.
// validate(v) returns an error string (shown under the field, blocks submit) or nothing.

import { children, createSignal, type JSX, mergeProps, Show, untrack } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { FieldLabel } from "../forms/FieldLabel.tsx";
import { wellStyle } from "../forms/wellStyle.ts";
import { Button } from "../keys/Button.tsx";
import { Modal } from "../layout/Modal.tsx";

/** Single-value text prompt: field focused + selected, inline validation, Enter submits. */
export interface PromptDialogProps {
  open?: boolean;
  title: JSX.Element;
  /** Explains what the value is for — shown between the title and the field. Same slot as children. */
  description?: JSX.Element;
  children?: JSX.Element;
  /** Small dim note under the field (format, limits). Replaced by the error while invalid. */
  hint?: JSX.Element;
  label?: string;
  /** Read once. */
  defaultValue?: string;
  placeholder?: string;
  mono?: boolean;
  /** Return an error string to block submit and show it under the field. */
  validate?: (v: string) => string | null | undefined;
  /** Empty (after trim) blocks submit. Default true. */
  required?: boolean;
  okLabel?: string;
  cancelLabel?: string;
  /** Receives the trimmed value. */
  onSubmit?: (v: string) => void;
  /** Cancel and Esc. */
  onCancel?: () => void;
  width?: number;
  inline?: boolean;
  autoFocus?: boolean;
}

export function PromptDialog(rawProps: PromptDialogProps): JSX.Element {
  const props = mergeProps(
    { open: true, mono: false, required: true, okLabel: "OK", cancelLabel: "Cancel", width: 340 },
    rawProps,
  );
  // Outside the Show, as upstream's state outlives a close.
  const [v, setV] = createSignal(untrack(() => props.defaultValue) ?? "");
  const [touched, setTouched] = createSignal(false);
  const [focus, setFocus] = createSignal(false);
  const err = () => (props.validate ? props.validate(v()) : null);
  const ok = () => !err() && (!props.required || v().trim() !== "");
  const submit = () => {
    setTouched(true);
    if (ok()) props.onSubmit?.(v().trim());
  };
  const shown = () => touched() && err();
  const cancel = () => props.onCancel?.();
  const desc = children(() => props.description);
  const extra = children(() => props.children);
  const hint = children(() => props.hint);
  return (
    <Show when={props.open}>
      <Modal
        title={props.title}
        onClose={props.onCancel && cancel}
        width={props.width}
        inline={props.inline}
        autoFocus={props.autoFocus}
        actions={
          <>
            <Button onClick={props.onCancel && cancel}>{props.cancelLabel}</Button>
            <Button variant="primary" disabled={!ok()} onClick={submit}>
              {props.okLabel}
            </Button>
          </>
        }
      >
        <div style={sx({ display: "flex", flexDirection: "column", gap: "8px" })}>
          <Show when={desc() || extra()}>
            <div>
              {desc()}
              {extra()}
            </div>
          </Show>
          <label style={sx({ display: "flex", flexDirection: "column", gap: "4px" })}>
            <Show when={props.label}>
              <FieldLabel>{props.label}</FieldLabel>
            </Show>
            <input
              type="text"
              data-autofocus=""
              data-select=""
              value={v()}
              placeholder={props.placeholder}
              spellcheck={false}
              aria-invalid={shown() ? true : undefined}
              onInput={(e) => {
                setV(e.currentTarget.value);
                setTouched(true);
              }}
              onFocus={() => setFocus(true)}
              onBlur={() => setFocus(false)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  submit();
                }
              }}
              style={sx(wellStyle({ focused: focus(), invalid: !!shown() }), {
                fontFamily: props.mono ? "var(--font-mono)" : "var(--font-sans)",
              })}
            />
            <Show
              when={shown()}
              fallback={
                <Show when={hint()}>
                  <span
                    style={sx({
                      fontSize: "var(--text-dense)",
                      lineHeight: 1.45,
                      color: "var(--ink-dim)",
                      textWrap: "pretty",
                    })}
                  >
                    {hint()}
                  </span>
                </Show>
              }
            >
              <span style={sx({ fontSize: "var(--text-dense)", color: "var(--danger-hint)" })}>{shown()}</span>
            </Show>
          </label>
        </div>
      </Modal>
    </Show>
  );
}
