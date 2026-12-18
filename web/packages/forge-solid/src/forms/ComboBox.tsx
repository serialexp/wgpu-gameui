// Port of components/forms/ComboBox.jsx (Forge DS snapshot 1797569150-6948).
//
// Type-to-filter well; matches are highlighted in accent, hovered row fills accent.

import { createMemo, createSignal, For, type JSX, mergeProps, Show, untrack } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { useSheetPlacement } from "../layout/placement.ts";
import { type DropdownOption, normOption } from "./Dropdown.tsx";
import { wellStyle } from "./wellStyle.ts";

/** Type-to-filter well with accent match highlighting. List opens below, or above when there's more room there. */
export interface ComboBoxProps {
  /** Strings, or objects for labels / disabled rows. */
  options: (string | DropdownOption)[];
  /** The starting text, read once (the field owns what is typed). */
  value?: string;
  onChange?: (v: string) => void;
  placeholder?: string;
}

export function ComboBox(rawProps: ComboBoxProps): JSX.Element {
  const props = mergeProps({ options: [] as (string | DropdownOption)[], value: "", placeholder: "Search…" }, rawProps);
  const [text, setText] = createSignal(untrack(() => props.value));
  const [open, setOpen] = createSignal(false);
  const [focus, setFocus] = createSignal(false);
  const [hot, setHot] = createSignal<string | null>(null);
  const q = () => text().toLowerCase();
  const matched = createMemo(() => props.options.map(normOption).filter((o) => o.label.toLowerCase().includes(q())));
  const show = () => open() && matched().length > 0;
  const [sheet, place] = useSheetPlacement(show);
  return (
    <div style={{ position: "relative" }}>
      <input
        type="text"
        value={text()}
        placeholder={props.placeholder}
        onInput={(e) => {
          setText(e.currentTarget.value);
          setOpen(true);
        }}
        onFocus={() => {
          setFocus(true);
          setOpen(true);
        }}
        onBlur={() => {
          setFocus(false);
          setOpen(false);
        }}
        style={sx(wellStyle({ focused: focus() }))}
      />
      <Show when={show()}>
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
              border: "1px solid rgba(0,0,0,0.7)",
              boxShadow: "var(--shadow-dropdown)",
            },
            place(),
          )}
        >
          <For each={matched()}>
            {(o) => {
              const m = o.label;
              const at = () => (q() ? m.toLowerCase().indexOf(q()) : -1);
              const h = () => hot() === o.value && !o.disabled;
              return (
                <div
                  title={o.disabled && o.reason ? o.reason : undefined}
                  onMouseEnter={() => setHot(o.value)}
                  onMouseDown={(e) => {
                    e.preventDefault();
                    if (o.disabled) return;
                    setText(m);
                    setOpen(false);
                    props.onChange?.(o.value);
                  }}
                  style={sx({
                    padding: "5px 8px",
                    borderRadius: "var(--radius)",
                    fontSize: "var(--text-menu)",
                    cursor: o.disabled ? "default" : "pointer",
                    background: h() ? "var(--accent)" : "transparent",
                    color: o.disabled ? "var(--ink-disabled)" : h() ? "var(--ink-on-accent)" : "var(--ink-row)",
                  })}
                >
                  <Show when={at() >= 0} fallback={m}>
                    {m.slice(0, at())}
                    <span
                      style={sx({
                        fontWeight: 600,
                        color: o.disabled ? "inherit" : h() ? "var(--ink-on-accent)" : "var(--accent-match)",
                      })}
                    >
                      {m.slice(at(), at() + q().length)}
                    </span>
                    {m.slice(at() + q().length)}
                  </Show>
                </div>
              );
            }}
          </For>
        </div>
      </Show>
    </div>
  );
}
