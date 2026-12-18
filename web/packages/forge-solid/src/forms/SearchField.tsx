// Port of components/forms/SearchField.jsx (Forge DS snapshot 1797569150-6948).
//
// Magnifier well with ghost clear key. With `scopes`, a latching scope key sits inside the well on the
// left and opens a small sheet — the search target is always visible where you type.

import { createEffect, createSignal, For, type JSX, mergeProps, onCleanup, Show } from "solid-js";
import { stopAtSurface } from "../foundation/surface.ts";
import { sx } from "../foundation/sx.ts";
import { Icon } from "../keys/Icon.tsx";
import { Key } from "../keys/Key.tsx";
import { useSheetPlacement } from "../layout/placement.ts";
import { FIELD_H, keepControlled } from "./wellStyle.ts";

export interface SearchScope {
  id: string;
  label: string;
  hint?: string;
  disabled?: boolean;
}

/** ⌕ well with ghost clear key; optional in-well scope key (Projects ▾ / Disk) that opens a small sheet. */
export interface SearchFieldProps {
  value?: string;
  onChange?: (v: string) => void;
  /** Default: "Search <scope>…" with scopes, else "Filter". */
  placeholder?: string;
  /** Search targets. Shows a scope key inside the well instead of the ⌕ glyph. */
  scopes?: SearchScope[];
  scope?: string;
  onScope?: (id: string) => void;
}

// A press on the scope key or its sheet must not reach the window listener that closes the sheet.

export function SearchField(rawProps: SearchFieldProps): JSX.Element {
  const props = mergeProps({ value: "" }, rawProps);
  const [focus, setFocus] = createSignal(false);
  const [open, setOpen] = createSignal(false);
  const [hov, setHov] = createSignal<string | null>(null);
  const [sheet, place] = useSheetPlacement(open);
  const cur = () => (props.scopes ? props.scopes.find((s) => s.id === props.scope) || props.scopes[0] : undefined);
  const ph = () => {
    const c = cur();
    return props.placeholder || (c ? `Search ${c.label.toLowerCase()}…` : "Filter");
  };
  createEffect(() => {
    if (!open()) return;
    const c = () => setOpen(false);
    const k = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("mousedown", c);
    window.addEventListener("keydown", k);
    onCleanup(() => {
      window.removeEventListener("mousedown", c);
      window.removeEventListener("keydown", k);
    });
  });
  return (
    <div
      style={sx({
        position: "relative",
        display: "flex",
        alignItems: "center",
        gap: "6px",
        height: FIELD_H,
        boxSizing: "border-box",
        padding: cur() ? "0 4px 0 2px" : "0 4px 0 10px",
        borderRadius: "var(--radius-search)",
        background: focus() ? "var(--well-focus)" : "var(--well)",
        border: `1px solid ${focus() ? "var(--accent)" : "var(--well-border)"}`,
        boxShadow: focus() ? "var(--well-focus-ring)" : "var(--well-inset)",
      })}
    >
      <Show
        when={cur()}
        fallback={
          <span style={sx({ display: "flex", color: "var(--ink-muted)" })}>
            <Icon name="magnifying-glass" size="var(--icon-key-sm)" />
          </span>
        }
      >
        {(c) => (
          <span
            onMouseDown={stopAtSurface}
            style={sx({
              display: "flex",
              borderRadius: "var(--radius-search) 3px 3px var(--radius-search)",
              overflow: "hidden",
            })}
          >
            <Key
              held={open()}
              travel={1}
              pad="2px 6px 2px 7px"
              fontSize={10.5}
              onClick={() => setOpen((o) => !o)}
              title="Search in"
            >
              <span>{c().label}</span>
              <span style={sx({ fontSize: "7px", color: "var(--ink-body-2)" })}>▾</span>
            </Key>
          </span>
        )}
      </Show>
      <input
        type="text"
        value={props.value}
        placeholder={ph()}
        onInput={(e) => {
          props.onChange?.(e.currentTarget.value);
          keepControlled(e.currentTarget, props.value);
        }}
        onFocus={() => setFocus(true)}
        onBlur={() => setFocus(false)}
        style={sx({
          flex: 1,
          minWidth: 0,
          background: "transparent",
          border: "none",
          outline: "none",
          fontFamily: "var(--font-sans)",
          fontSize: "var(--text-body)",
          color: "var(--ink-value)",
        })}
      />
      <Show when={props.value} fallback={<span style={sx({ width: "16px", height: "18px" })} />}>
        <span style={sx({ display: "flex", borderRadius: "var(--radius-search)", overflow: "hidden" })}>
          <Key tone="ghost" size={16} pad="0" travel={1} onClick={() => props.onChange?.("")}>
            <Icon name="x" weight="bold" size={10} />
          </Key>
        </span>
      </Show>
      <Show when={open() && cur()}>
        {(c) => (
          <div
            ref={sheet}
            onMouseDown={stopAtSurface}
            style={sx(
              {
                left: "1px",
                minWidth: "140px",
                zIndex: "var(--z-sheet)",
                padding: "var(--pad-sheet)",
                borderRadius: "var(--radius)",
                background: "var(--surface-dropdown)",
                backdropFilter: "var(--blur-sheet)",
                border: "1px solid var(--edge-sheet)",
                boxShadow: "var(--shadow-dropdown)",
              },
              place(),
            )}
          >
            <div
              style={sx({
                padding: "4px 8px 3px",
                fontFamily: "var(--font-mono)",
                fontSize: "var(--text-caption)",
                letterSpacing: "var(--track-caption)",
                textTransform: "uppercase",
                color: "var(--ink-label)",
              })}
            >
              search in
            </div>
            <For each={props.scopes}>
              {(s) => {
                const on = () => s.id === c().id;
                const h = () => hov() === s.id && !s.disabled;
                return (
                  <div
                    onMouseEnter={() => setHov(s.id)}
                    onMouseLeave={() => setHov(null)}
                    onClick={() => {
                      if (s.disabled) return;
                      props.onScope?.(s.id);
                      setOpen(false);
                    }}
                    style={sx({
                      display: "flex",
                      alignItems: "center",
                      gap: "7px",
                      height: "var(--h-menu-row)",
                      padding: "0 8px",
                      borderRadius: "var(--radius)",
                      cursor: "default",
                      background: h() ? "var(--accent)" : "transparent",
                      boxShadow: h() ? "var(--row-hover-inset)" : "none",
                      color: s.disabled ? "var(--ink-disabled)" : h() ? "var(--ink-on-accent)" : "var(--ink-menu)",
                      fontSize: "var(--text-menu)",
                    })}
                  >
                    <span
                      style={sx({
                        width: "10px",
                        fontSize: "10px",
                        color: h() ? "var(--ink-on-accent)" : "var(--accent-tick)",
                      })}
                    >
                      {on() ? "✓" : ""}
                    </span>
                    <span style={{ flex: 1 }}>{s.label}</span>
                    <Show when={s.hint}>
                      <span
                        style={sx({
                          fontFamily: "var(--font-mono)",
                          fontSize: "var(--text-meta)",
                          color: s.disabled
                            ? "var(--ink-disabled-key)"
                            : h()
                              ? "var(--ink-on-accent-2)"
                              : "var(--ink-shortcut)",
                        })}
                      >
                        {s.hint}
                      </span>
                    </Show>
                  </div>
                );
              }}
            </For>
          </div>
        )}
      </Show>
    </div>
  );
}
