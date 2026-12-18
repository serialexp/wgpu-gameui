// Port of components/keys/SplitButton.jsx (Forge DS snapshot 1797569150-6948).
//
// Split key: the main half runs the action, the ▾ half opens a MenuSheet of alternatives
// (merge methods, export formats). Two keys of one tone a 1px seam apart, inner corners
// squared so they read as one control; the ▾ half stays held while its menu is open. Its glyph
// keeps the label's line height (11px × 1.2) so both halves are the same height.
// The menu closes on pick, outside press or Esc. The consumer owns what a pick does:
// switch the main half to it (a preference, like a merge method) or run it once.

import { createEffect, createSignal, type JSX, mergeProps, onCleanup, Show } from "solid-js";
import { MenuSheet, type MenuItem } from "../chrome/MenuSheet.tsx";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { Key, type KeyTone } from "./Key.tsx";

const SPLIT_TONE: Record<string, KeyTone> = { primary: "accent", default: "default", danger: "danger" };

/** Split key: the main half runs the action, the ▾ half opens a MenuSheet of alternatives. */
export interface SplitButtonProps {
  variant?: "primary" | "default" | "danger";
  /** The main half's label: the action it runs now. */
  children?: JSX.Element;
  /** The main half. */
  onClick?: () => void;
  /** The alternatives, as MenuSheet items; mark the current one with `radio: true`. */
  items: MenuItem[];
  /** A menu row was picked: its label. The menu has already closed. */
  onSelect?: (label: string) => void;
  /** Both halves. */
  disabled?: boolean;
  /** Only the ▾ half (also off when there are no items). */
  menuDisabled?: boolean;
  menuTitle?: string;
  menuMinWidth?: number;
  /** Which edge the menu lines up with. Default "end" (right). */
  align?: "start" | "end";
  /** Tooltip on the main half. */
  title?: string;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
}

const MAIN: SxStyle = { borderTopRightRadius: 0, borderBottomRightRadius: 0 };
const MORE: SxStyle = { borderTopLeftRadius: 0, borderBottomLeftRadius: 0 };

export function SplitButton(rawProps: SplitButtonProps): JSX.Element {
  const props = mergeProps({ variant: "default", disabled: false, menuMinWidth: 200, align: "end" }, rawProps);
  const [open, setOpen] = createSignal(false);
  let root: HTMLSpanElement | undefined;
  createEffect(() => {
    if (!open()) return;
    const down = (e: MouseEvent) => {
      if (root && !root.contains(e.target as Node)) setOpen(false);
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        setOpen(false);
      }
    };
    document.addEventListener("mousedown", down, true);
    window.addEventListener("keydown", key, true);
    onCleanup(() => {
      document.removeEventListener("mousedown", down, true);
      window.removeEventListener("keydown", key, true);
    });
  });
  const tone = () => SPLIT_TONE[props.variant] ?? "default";
  const offMenu = () => props.disabled || !!props.menuDisabled || !(props.items ?? []).length;
  return (
    <span
      ref={root}
      style={sx({ position: "relative", display: "inline-flex", gap: "1px", verticalAlign: "top" }, props.style)}
    >
      <Key tone={tone()} disabled={props.disabled} title={props.title} onClick={props.onClick} style={MAIN} faceStyle={MAIN}>
        {props.children}
      </Key>
      <Key
        tone={tone()}
        disabled={offMenu()}
        held={open()}
        title="More options"
        pad="6px 6px"
        onClick={() => setOpen((o) => !o)}
        style={MORE}
        faceStyle={MORE}
      >
        <span aria-hidden="true" style={{ "font-size": "9px", "line-height": "13.2px" }}>
          ▾
        </span>
      </Key>
      <Show when={open()}>
        <div
          style={sx({
            position: "absolute",
            top: "calc(100% + 4px)",
            [props.align === "start" ? "left" : "right"]: 0,
            zIndex: "var(--z-sheet)",
          })}
        >
          <MenuSheet
            items={props.items ?? []}
            title={props.menuTitle}
            minWidth={props.menuMinWidth}
            onSelect={(label) => {
              setOpen(false);
              props.onSelect?.(label);
            }}
          />
        </div>
      </Show>
    </span>
  );
}
