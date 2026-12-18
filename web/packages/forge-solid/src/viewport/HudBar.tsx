// Port of components/viewport/HudBar.jsx (Forge DS snapshot 1797569150-6948).
//
// HUD glass: floats over the 3D scene, so it must read on any pixel behind it — dark, blurred, hard-edged.

import {
  children,
  createContext,
  createEffect,
  createMemo,
  createSignal,
  type JSX,
  mergeProps,
  onCleanup,
  Show,
  useContext,
} from "solid-js";
import { MenuSheet } from "../chrome/MenuSheet.tsx";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { Key } from "../keys/Key.tsx";

/** Glass surface for anything floating over the 3D scene. Spread into a style. */
export const hudGlass: SxStyle = {
  background: "rgba(16,20,24,0.74)",
  backdropFilter: "blur(14px) saturate(1.2)",
  WebkitBackdropFilter: "blur(14px) saturate(1.2)",
  border: "1px solid rgba(0,0,0,0.65)",
  boxShadow: "0 4px 14px rgba(0,0,0,0.45), inset 0 1px 0 rgba(255,255,255,0.09)",
  borderRadius: "var(--radius-panel)",
};

/** Same as hudGlass, exposed on the DS namespace. */
export const HudGlassStyle: SxStyle = hudGlass;

// hudGlass's backdrop-filter makes each bar its own stacking context, so a sheet opened inside it can't
// out-rank a later glass sibling by z-index alone. The bar lifts itself to --z-sheet while one is open.
const HudLift = createContext<((on: boolean) => void) | null>(null);

/** Floating strip of HUD keys pinned to a viewport edge or corner. */
export interface HudBarProps {
  children?: JSX.Element;
  vertical?: boolean;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
}

export function HudBar(rawProps: HudBarProps): JSX.Element {
  const props = mergeProps({ vertical: false }, rawProps);
  const [open, setOpen] = createSignal(0);
  const lift = (on: boolean) => setOpen((n) => Math.max(0, n + (on ? 1 : -1)));
  return (
    <HudLift.Provider value={lift}>
      <div
        style={sx(
          {
            position: "relative",
            zIndex: open() ? "var(--z-sheet)" : "var(--z-overlay)",
            display: "inline-flex",
            flexDirection: props.vertical ? "column" : "row",
            alignItems: props.vertical ? "stretch" : "center",
            gap: "2px",
            padding: "2px",
          },
          hudGlass,
          props.style,
        )}
      >
        {props.children}
      </div>
    </HudLift.Provider>
  );
}

export interface HudSepProps {
  vertical?: boolean;
}

export function HudSep(props: HudSepProps): JSX.Element {
  return (
    <span
      style={sx(
        props.vertical
          ? { height: "1px", margin: "2px 3px", background: "rgba(0,0,0,0.6)", boxShadow: "0 1px 0 rgba(255,255,255,0.06)" }
          : {
              width: "1px",
              alignSelf: "stretch",
              margin: "3px 2px",
              background: "rgba(0,0,0,0.6)",
              boxShadow: "1px 0 0 rgba(255,255,255,0.06)",
            },
      )}
    />
  );
}

/** HUD toggle or action key. `on` latches it. */
export interface HudKeyProps {
  on?: boolean;
  onClick?: () => void;
  title?: string;
  children?: JSX.Element;
  width?: string;
  mono?: boolean;
  disabled?: boolean;
}

// A HUD toggle or action. `on` latches it (accent), so state is visible from across the room.
export function HudKey(props: HudKeyProps): JSX.Element {
  const kids = children(() => props.children);
  // size makes a square key — only for a single glyph; text keys size from padding.
  const glyph = () => {
    const c = kids();
    return typeof c === "string" && [...c].length === 1;
  };
  return (
    <Key
      tone={props.on ? "latch" : "ghost"}
      size={glyph() ? 20 : undefined}
      pad={glyph() ? "0" : "3px 7px"}
      width={props.width}
      fontSize={10.5}
      mono={props.mono}
      title={props.title}
      disabled={props.disabled}
      onClick={props.onClick && (() => props.onClick?.())}
    >
      {kids()}
    </Key>
  );
}

export interface HudSelectOption {
  value: string;
  label?: string;
  /** Shown on the key instead of label. */
  short?: string;
  shortcut?: string;
  disabled?: boolean;
  reason?: string;
}

/** HUD key showing its current value; opens a radio MenuSheet below (or above with `up`). */
export interface HudSelectProps {
  value?: string;
  options: (string | HudSelectOption)[];
  onChange?: (v: string) => void;
  /** Sheet title and key tooltip. */
  title?: string;
  /** Tiny uppercase prefix on the key, e.g. "Grid". */
  caption?: string;
  /** Open upward — for bars on the bottom edge. */
  up?: boolean;
}

type NormalHudOption = HudSelectOption & { label: string };

// A HUD key that shows its current value and opens a radio list below (or above, near the bottom edge).
export function HudSelect(rawProps: HudSelectProps): JSX.Element {
  const props = mergeProps({ options: [] as (string | HudSelectOption)[], up: false }, rawProps);
  const [open, setOpen] = createSignal(false);
  let wrap: HTMLSpanElement | undefined;
  const opts = createMemo<NormalHudOption[]>(() =>
    props.options.map((o) => (typeof o === "string" ? { value: o, label: o } : { label: o.value, ...o }) as NormalHudOption),
  );
  const cur = () => opts().find((o) => o.value === props.value);
  const items = createMemo(() =>
    opts().map((o) => ({
      label: o.label,
      shortcut: o.shortcut,
      radio: true,
      checked: o.value === props.value,
      disabled: o.disabled,
      reason: o.reason,
    })),
  );
  const pick = (label: string) => {
    const o = opts().find((x) => x.label === label);
    setOpen(false);
    if (o) props.onChange?.(o.value);
  };
  const lift = useContext(HudLift);
  createEffect(() => {
    if (!open() || !lift) return;
    lift(true);
    onCleanup(() => lift(false));
  });
  createEffect(() => {
    if (!open()) return;
    const down = (e: MouseEvent) => {
      if (wrap && !wrap.contains(e.target as Node)) setOpen(false);
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        setOpen(false);
      }
    };
    document.addEventListener("mousedown", down);
    window.addEventListener("keydown", key, true);
    onCleanup(() => {
      document.removeEventListener("mousedown", down);
      window.removeEventListener("keydown", key, true);
    });
  });
  return (
    <span ref={wrap} style={{ position: "relative", display: "inline-flex" }}>
      <Key tone={open() ? "latch" : "ghost"} pad="3px 5px 3px 7px" fontSize={10.5} title={props.title} onClick={() => setOpen(!open())}>
        <span style={{ display: "flex", "align-items": "center", gap: "5px" }}>
          <Show when={props.caption}>
            <span
              style={sx({
                fontFamily: "var(--font-mono)",
                fontSize: "8.5px",
                letterSpacing: "0.1em",
                textTransform: "uppercase",
                color: open() ? "inherit" : "var(--ink-caption)",
              })}
            >
              {props.caption}
            </span>
          </Show>
          <span>{cur() ? cur()?.short || cur()?.label : props.value}</span>
          <span style={{ "font-size": "7px", opacity: 0.7 }}>▾</span>
        </span>
      </Key>
      <Show when={open()}>
        <span
          style={sx({ position: "absolute", left: 0, [props.up ? "bottom" : "top"]: "calc(100% + 5px)", zIndex: "var(--z-sheet)" })}
        >
          <MenuSheet
            minWidth={140}
            title={props.title}
            items={items()}
            onSelect={pick}
          />
        </span>
      </Show>
    </span>
  );
}
