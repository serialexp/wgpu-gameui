// Port of components/chrome/MenuBar.jsx (Forge DS snapshot 1797569150-6948).
//
// 26px bar with menu tracking: mousedown opens; while any menu is open, hovering another title
// switches instantly. Escape / outside click / activation closes the stack.
// menus = [{ label, items }]

import { createEffect, createSignal, For, type JSX, mergeProps, onCleanup, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { useSheetPlacement } from "../layout/placement.ts";
import { type MenuItem, MenuSheet } from "./MenuSheet.tsx";

export interface MenuBarMenu {
  label: string;
  items: MenuItem[];
}

/** 26px application menu bar with menu tracking. */
export interface MenuBarProps {
  brand?: string;
  menus: MenuBarMenu[];
  document?: string;
  dirty?: boolean;
  onSelect?: (item: string, menu: string) => void;
}

function BarMenu(props: { items: MenuItem[]; onSelect: (label: string) => void }): JSX.Element {
  const [ref, place] = useSheetPlacement(true, { gap: 0 });
  return <MenuSheet sheetRef={ref} items={props.items} onSelect={props.onSelect} style={{ left: 0, ...place() }} />;
}

export function MenuBar(rawProps: MenuBarProps): JSX.Element {
  const props = mergeProps({ brand: "FORGE", menus: [] as MenuBarMenu[], dirty: false }, rawProps);
  const [open, setOpen] = createSignal<number | null>(null);
  const [hov, setHov] = createSignal<number | null>(null);
  let bar: HTMLDivElement | undefined;
  createEffect(() => {
    if (open() == null) return;
    const d = (e: MouseEvent) => {
      if (bar && !bar.contains(e.target as Node)) setOpen(null);
    };
    const k = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(null);
    };
    window.addEventListener("mousedown", d);
    window.addEventListener("keydown", k);
    onCleanup(() => {
      window.removeEventListener("mousedown", d);
      window.removeEventListener("keydown", k);
    });
  });
  return (
    <div
      ref={bar}
      style={sx({
        position: "relative",
        zIndex: "var(--z-sticky)",
        display: "flex",
        alignItems: "stretch",
        gap: "var(--gap-bar)",
        height: "var(--h-menubar)",
        padding: "0 4px",
        boxSizing: "border-box",
        background: "var(--surface-menubar)",
        borderBottom: "1px solid #030405",
        boxShadow: "var(--hi-bar)",
        fontFamily: "var(--font-sans)",
      })}
    >
      <span
        style={sx({
          display: "flex",
          alignItems: "center",
          padding: "0 9px 0 6px",
          fontFamily: "var(--font-mono)",
          fontSize: "9px",
          letterSpacing: "var(--track-brand)",
          textTransform: "uppercase",
          color: "var(--ink-brand)",
        })}
      >
        {props.brand}
      </span>
      <For each={props.menus}>
        {(m, i) => {
          const o = () => open() === i();
          const h = () => hov() === i();
          return (
            <span
              style={{ position: "relative", display: "flex" }}
              onMouseDown={() => setOpen(o() ? null : i())}
              onMouseEnter={() => {
                setHov(i());
                if (open() != null) setOpen(i());
              }}
              onMouseLeave={() => setHov(null)}
            >
              <span
                style={sx({
                  display: "flex",
                  alignItems: "center",
                  padding: "0 9px",
                  fontSize: "var(--text-menu)",
                  cursor: "default",
                  userSelect: "none",
                  background: o() ? "var(--accent)" : h() ? "rgba(255,255,255,0.09)" : "transparent",
                  color: o() ? "var(--ink-on-accent)" : "var(--ink-title)",
                  textShadow: o() ? "none" : "var(--carve)",
                })}
              >
                {m.label}
              </span>
              <Show when={o()}>
                <BarMenu
                  items={m.items}
                  onSelect={(l) => {
                    setOpen(null);
                    props.onSelect?.(l, m.label);
                  }}
                />
              </Show>
            </span>
          );
        }}
      </For>
      <Show when={props.document}>
        <span
          style={sx({
            marginLeft: "auto",
            display: "flex",
            alignItems: "center",
            gap: "7px",
            padding: "0 9px",
            fontFamily: "var(--font-mono)",
            fontSize: "10px",
            color: "var(--ink-shortcut)",
          })}
        >
          {props.document}
          <Show when={props.dirty}>
            <span
              style={sx({
                width: "5px",
                height: "5px",
                borderRadius: "3px",
                background: "var(--accent-dirty)",
                boxShadow: "0 0 6px var(--accent-glow)",
              })}
            />
          </Show>
        </span>
      </Show>
    </div>
  );
}
