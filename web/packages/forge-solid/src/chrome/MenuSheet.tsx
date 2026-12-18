// Port of components/chrome/MenuSheet.jsx (Forge DS snapshot 1797569150-6948).
//
// Dropdown / context / popover sheet. Rows: tick · label · shortcut · submenu arrow.
// items = [{ label, shortcut?, checked?, radio?, disabled?, reason?, danger?, submenu?: items, separator? }]
// Disabled rows stay visible (menus keep their shape) but never hover, open, or fire.

import { createSignal, Index, type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { useSheetPlacement } from "../layout/placement.ts";

export interface MenuItem {
  label?: string;
  shortcut?: string;
  checked?: boolean;
  radio?: boolean;
  /** Dimmed, no hover, never fires or opens its submenu. */
  disabled?: boolean;
  /** Why it's disabled — row tooltip. */
  reason?: string;
  danger?: boolean;
  submenu?: MenuItem[];
  separator?: boolean;
}

/** Floating menu sheet: 22px rows, tick · label · shortcut · arrow. */
export interface MenuSheetProps {
  items: MenuItem[];
  onSelect?: (label: string) => void;
  minWidth?: number;
  title?: string;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
  /** Ref callback for the sheet root (used for placement measurement). */
  sheetRef?: (el: HTMLDivElement) => void;
}

function Submenu(props: { items: MenuItem[]; onSelect?: (label: string) => void }): JSX.Element {
  const [ref, place] = useSheetPlacement(true, { axis: "x", gap: 2, offset: -4 });
  return <MenuSheet sheetRef={ref} items={props.items} onSelect={props.onSelect} style={place()} />;
}

export function MenuSheet(rawProps: MenuSheetProps): JSX.Element {
  const props = mergeProps({ minWidth: 218 }, rawProps);
  const [hot, setHot] = createSignal<number | null>(null);
  return (
    <div
      ref={(el) => props.sheetRef?.(el)}
      // Deviation: a native listener, not Solid's delegated `onMouseDown`. The
      // delegated one runs at the document, where stopping propagation can no
      // longer keep the press from document-level outside-press listeners
      // (ContextMenu's, a host app's); React's root listener stops it first.
      on:mousedown={(e) => e.stopPropagation()}
      style={sx(
        {
          minWidth: `${props.minWidth}px`,
          padding: "var(--pad-sheet)",
          borderRadius: "var(--radius)",
          background: "var(--surface-sheet)",
          backdropFilter: "var(--blur-sheet)",
          border: "1px solid #030405",
          boxShadow: "var(--shadow-sheet)",
          zIndex: "var(--z-sheet)",
          boxSizing: "border-box",
        },
        props.style,
      )}
    >
      <Show when={props.title}>
        <div
          style={sx({
            padding: "5px 8px 4px",
            fontFamily: "var(--font-mono)",
            fontSize: "9px",
            letterSpacing: "var(--track-caption)",
            textTransform: "uppercase",
            color: "var(--ink-caption)",
          })}
        >
          {props.title}
        </div>
      </Show>
      <Index each={props.items ?? []}>
        {(it, i) => (
          <Show
            when={!it().separator}
            fallback={<div style={sx({ height: "1px", margin: "3px 6px", background: "#0a0c0d", boxShadow: "0 1px 0 #262b2f" })} />}
          >
            {(() => {
              const off = () => !!it().disabled;
              const h = () => hot() === i && !off();
              const ink = () =>
                off()
                  ? "var(--ink-disabled)"
                  : h()
                    ? "var(--ink-on-accent)"
                    : it().danger
                      ? "var(--danger-text)"
                      : "var(--ink-menu)";
              return (
                <div
                  title={off() && it().reason ? it().reason : undefined}
                  style={{ position: "relative" }}
                  onMouseEnter={() => setHot(i)}
                  onMouseLeave={() => !(it().submenu && !off()) && setHot(null)}
                >
                  <div
                    onClick={(e) => {
                      e.stopPropagation();
                      const item = it();
                      if (!off() && !item.submenu && props.onSelect) props.onSelect(item.label ?? "");
                    }}
                    style={sx({
                      display: "flex",
                      alignItems: "center",
                      gap: "7px",
                      height: "var(--h-menu-row)",
                      padding: "0 8px",
                      borderRadius: "var(--radius)",
                      cursor: off() ? "default" : "pointer",
                      userSelect: "none",
                      background: h() ? "var(--accent)" : "transparent",
                      boxShadow: h() ? "var(--row-hover-inset)" : "none",
                      textShadow: h() ? "none" : "var(--carve)",
                    })}
                  >
                    <span
                      style={sx({
                        width: "10px",
                        fontSize: "10px",
                        color: off() ? "var(--ink-disabled-glyph)" : h() ? "var(--ink-on-accent)" : "var(--accent-tick)",
                      })}
                    >
                      {it().checked ? "✓" : it().radio ? "•" : ""}
                    </span>
                    <span style={sx({ flex: 1, fontSize: "var(--text-menu)", whiteSpace: "nowrap", color: ink() })}>
                      {it().label}
                    </span>
                    <Show when={it().shortcut}>
                      <span
                        style={sx({
                          fontFamily: "var(--font-mono)",
                          fontSize: "10px",
                          whiteSpace: "nowrap",
                          color: off()
                            ? "var(--ink-disabled-key)"
                            : h()
                              ? "var(--ink-on-accent-2)"
                              : "var(--ink-shortcut)",
                        })}
                      >
                        {it().shortcut}
                      </span>
                    </Show>
                    <span
                      style={sx({
                        width: "8px",
                        fontSize: "7px",
                        color: off() ? "var(--ink-disabled-key)" : h() ? "var(--ink-on-accent)" : "var(--ink-shortcut)",
                      })}
                    >
                      {it().submenu ? "▸" : ""}
                    </span>
                  </div>
                  <Show when={h() && it().submenu}>
                    {(sub) => <Submenu items={sub()} onSelect={props.onSelect} />}
                  </Show>
                </div>
              );
            })()}
          </Show>
        )}
      </Index>
    </div>
  );
}
