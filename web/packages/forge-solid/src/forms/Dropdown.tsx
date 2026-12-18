// Port of components/forms/Dropdown.jsx (Forge DS snapshot 1797569150-6948).
//
// Closed trigger is a well; the open list is a raised sheet that opens where the space is.

import { createEffect, createSignal, For, type JSX, mergeProps, onCleanup, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { useSheetPlacement } from "../layout/placement.ts";
import { FieldLabel } from "./FieldLabel.tsx";
import { wellStyle } from "./wellStyle.ts";

export interface DropdownOption {
  value: string;
  label?: string;
  disabled?: boolean;
  /** Why it's disabled — shown as the row's tooltip. */
  reason?: string;
}

/** An option with its label filled in (the value, when it has none). */
export type NormalOption = DropdownOption & { label: string };

/** Strings become `{ value, label }`; objects get their value as label when they have none. */
export function normOption(o: string | DropdownOption): NormalOption {
  return typeof o === "string" ? { value: o, label: o } : { ...o, label: o.label ?? o.value };
}

/** Well trigger opening a raised sheet list with a ✓ on the current value. Opens below, or above when there's more room there. */
export interface DropdownProps {
  label?: string;
  /** Strings, or objects for labels / disabled rows. */
  options: (string | DropdownOption)[];
  value?: string;
  onChange?: (v: string) => void;
  mixed?: boolean;
  placeholder?: string;
}

export function Dropdown(rawProps: DropdownProps): JSX.Element {
  const props = mergeProps({ options: [] as (string | DropdownOption)[], mixed: false, placeholder: "Select…" }, rawProps);
  const [open, setOpen] = createSignal(false);
  const [hot, setHot] = createSignal<string | null>(null);
  let ref!: HTMLDivElement;
  const [sheet, place] = useSheetPlacement(open);
  createEffect(() => {
    if (!open()) return;
    const close = (e: MouseEvent) => {
      if (!ref.contains(e.target as Node)) setOpen(false);
    };
    const k = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("mousedown", close);
    window.addEventListener("keydown", k);
    onCleanup(() => {
      window.removeEventListener("mousedown", close);
      window.removeEventListener("keydown", k);
    });
  });
  const opts = () => props.options.map(normOption);
  const shown = () => {
    if (props.mixed) return "Mixed";
    const cur = opts().find((o) => o.value === props.value);
    return cur ? cur.label : props.value != null ? props.value : props.placeholder;
  };
  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "4px" })}>
      <Show when={props.label}>
        <FieldLabel>{props.label}</FieldLabel>
      </Show>
      <div ref={ref} style={{ position: "relative" }}>
        <div
          onClick={() => setOpen((o) => !o)}
          style={sx(wellStyle({ focused: open() }), {
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            cursor: "pointer",
            userSelect: "none",
          })}
        >
          <span
            style={sx({ fontSize: "var(--text-body)", color: props.mixed ? "var(--ink-disabled)" : "var(--ink-emph)" })}
          >
            {shown()}
          </span>
          <span style={sx({ fontSize: "8px", color: "var(--ink-body-2)" })}>▾</span>
        </div>
        <Show when={open()}>
          <div
            ref={sheet}
            style={sx(
              {
                left: 0,
                right: 0,
                zIndex: "var(--z-sheet)",
                padding: "2px",
                borderRadius: "var(--radius)",
                boxSizing: "border-box",
                background: "var(--surface-dropdown)",
                backdropFilter: "blur(20px)",
                border: "1px solid rgba(0,0,0,0.7)",
                boxShadow: "var(--shadow-dropdown)",
              },
              place(),
            )}
          >
            <For each={opts()}>
              {(o) => {
                const on = () => props.value === o.value;
                const h = () => hot() === o.value && !o.disabled;
                return (
                  <div
                    title={o.disabled && o.reason ? o.reason : undefined}
                    onClick={() => {
                      if (o.disabled) return;
                      props.onChange?.(o.value);
                      setOpen(false);
                    }}
                    onMouseEnter={() => setHot(o.value)}
                    onMouseLeave={() => setHot(null)}
                    style={sx({
                      display: "flex",
                      alignItems: "center",
                      gap: "6px",
                      padding: "4px 7px",
                      borderRadius: "var(--radius)",
                      fontSize: "var(--text-menu)",
                      cursor: o.disabled ? "default" : "pointer",
                      background: h() ? "var(--accent-wash)" : "transparent",
                      color: o.disabled ? "var(--ink-disabled)" : on() ? "var(--ink-white)" : "var(--ink-cell)",
                    })}
                  >
                    <span
                      style={sx({ width: "9px", fontSize: "9px", color: on() ? "var(--accent-tick)" : "transparent" })}
                    >
                      ✓
                    </span>
                    <span>{o.label}</span>
                  </div>
                );
              }}
            </For>
          </div>
        </Show>
      </div>
    </div>
  );
}
