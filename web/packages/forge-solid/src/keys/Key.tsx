// Port of components/keys/Key.jsx (Forge DS snapshot 1797569150-6948).
//
// The key: a face plate on a plinth. Pressing moves the plinth's bottom padding to the top,
// so the face drops into its own shadow without the footprint moving. No transitions.

import { createSignal, type JSX, mergeProps } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { ringStyle, useFocusRing } from "../layout/focus.ts";

export type KeyTone = "default" | "accent" | "danger" | "ghost" | "sunken" | "latch";

/** The press primitive — a face plate on a plinth; everything you press in Forge is a Key. */
export interface KeyProps {
  tone?: KeyTone;
  held?: boolean;
  disabled?: boolean;
  hollow?: boolean;
  travel?: number;
  radius?: number;
  size?: number;
  width?: string;
  pad?: string;
  fontSize?: number;
  mono?: boolean;
  block?: boolean;
  flex?: boolean;
  color?: string;
  title?: string;
  onClick?: () => void;
  children?: JSX.Element;
  /** React-form style (camelCase or kebab-case) for the plinth, applied last. */
  style?: SxStyle;
  /** React-form style for the face, applied last. */
  faceStyle?: SxStyle;
  /** Tab-reachable. Defaults to true when `onClick` is set and not disabled. Enter clicks; Space presses on keydown, clicks on keyup. */
  focusable?: boolean;
  /** Force the focus ring — for composites that own focus themselves (Checkbox) and specimens. */
  ring?: boolean;
}

/** The face's colours for a tone, pressed (`p`) or hovered (`h`). */
export function toneStyle(tone: KeyTone, p: boolean, h: boolean): SxStyle {
  if (tone === "accent") {
    const k = p ? "-pressed" : h ? "-hover" : "";
    return {
      background: `linear-gradient(180deg, var(--accent-key${k}-top), var(--accent-key${k}-bottom))`,
      border: "1px solid rgba(0,0,0,0.5)",
      boxShadow: p ? "var(--accent-key-inset-pressed)" : "var(--accent-key-inset)",
      color: "var(--ink-on-accent-key)",
      textShadow: "var(--carve-on-light)",
      fontWeight: 600,
    };
  }
  if (tone === "danger") {
    const k = p ? "-pressed" : h ? "-hover" : "";
    return {
      background: `linear-gradient(180deg, var(--danger-key${k}-top), var(--danger-key${k}-bottom))`,
      border: "1px solid rgba(0,0,0,0.55)",
      boxShadow: p ? "var(--danger-key-inset-pressed)" : "var(--danger-key-inset)",
      color: "var(--danger-key-ink)",
    };
  }
  if (tone === "latch") {
    return {
      background: p
        ? "linear-gradient(180deg, var(--accent-latch-top), var(--accent-latch-bottom))"
        : h
          ? "var(--key-face-hover)"
          : "var(--key-face)",
      border: `1px solid ${p ? "rgba(0,0,0,0.55)" : "var(--key-border)"}`,
      boxShadow: p ? "var(--key-inset-latched)" : h ? "var(--key-inset-hover)" : "var(--key-inset)",
      color: p ? "var(--ink-on-latch)" : h ? "var(--ink-value)" : "var(--ink-icon)",
    };
  }
  if (tone === "ghost") {
    return {
      background: p ? "rgba(255,255,255,0.04)" : h ? "rgba(255,255,255,0.08)" : "transparent",
      border: `1px solid rgba(0,0,0,${h || p ? 0.4 : 0.25})`,
      boxShadow: p ? "inset 0 1px 2px rgba(0,0,0,0.3)" : h ? "inset 0 1px 0 rgba(255,255,255,0.1)" : "none",
      color: p ? "var(--ink-glyph)" : "var(--ink-cell)",
    };
  }
  if (tone === "sunken") {
    return {
      background: "rgba(0,0,0,0.45)",
      border: "1px solid var(--well-border)",
      boxShadow: "var(--sunken-key-inset)",
      color: "var(--ink-muted)",
    };
  }
  return {
    background: p ? "var(--key-face-pressed)" : h ? "var(--key-face-hover)" : "var(--key-face)",
    border: `1px solid ${p ? "var(--key-border-pressed)" : "var(--key-border)"}`,
    boxShadow: p ? "var(--key-inset-pressed)" : h ? "var(--key-inset-hover)" : "var(--key-inset)",
    color: p ? "var(--ink-2)" : h ? "var(--ink-max)" : "var(--ink-emph)",
  };
}

export function Key(rawProps: KeyProps): JSX.Element {
  const props = mergeProps(
    { tone: "default" as KeyTone, held: false, disabled: false, hollow: false, fontSize: 11, mono: false },
    rawProps,
  );
  const [hover, setHover] = createSignal(false);
  const [down, setDown] = createSignal(false);
  const [ringF, fp] = useFocusRing();
  const canFocus = () => !props.disabled && (props.focusable != null ? props.focusable : !!props.onClick);
  const ring = () => !!props.ring || (canFocus() && ringF());
  // Solid binds event handlers once, so each one asks the props it depends on
  // when it runs, where upstream swaps the handlers out by render.
  const click = () => props.onClick?.();
  const keyDown = (e: KeyboardEvent) => {
    if (!canFocus()) return;
    if (e.key === " ") {
      e.preventDefault();
      setDown(true);
    }
    if (e.key === "Enter") {
      e.preventDefault();
      click();
    }
  };
  const keyUp = (e: KeyboardEvent) => {
    if (!canFocus()) return;
    if (e.key === " ") {
      e.preventDefault();
      setDown(false);
      click();
    }
  };
  const pressed = () => !props.disabled && (down() || props.held);
  const hov = () => !props.disabled && !props.held && hover();
  const r = () => (props.radius != null ? `${props.radius}px` : "var(--radius)");
  const plinth = () => {
    const t = props.travel != null ? `${props.travel}px` : "var(--travel)";
    return sx(
      {
        display: props.block || props.flex ? "block" : "inline-block",
        flex: props.flex ? 1 : undefined,
        width: props.width,
        borderRadius: r(),
        background: props.hollow ? "transparent" : "var(--plinth)",
        paddingTop: pressed() ? t : 0,
        paddingBottom: pressed() ? 0 : t,
        cursor: props.disabled ? "default" : "pointer",
        userSelect: "none",
        boxSizing: "border-box",
        opacity: props.disabled ? 0.45 : 1,
        verticalAlign: "top",
      },
      ringStyle(ring(), props.hollow ? "tight" : undefined),
      props.style,
    );
  };
  const face = () =>
    sx(
      {
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        gap: "6px",
        textAlign: "center",
        fontSize: `${props.fontSize}px`,
        fontWeight: 500,
        lineHeight: 1.2,
        whiteSpace: "nowrap",
        padding: props.pad != null ? props.pad : props.size ? 0 : "var(--pad-key)",
        width: props.size ? `${props.size}px` : undefined,
        height: props.size ? `${props.size}px` : undefined,
        boxSizing: "border-box",
        borderRadius: r(),
        textShadow: "var(--carve)",
        fontFamily: props.mono ? "var(--font-mono)" : "var(--font-sans)",
      },
      toneStyle(props.tone, pressed(), hov()),
      props.held && props.tone === "default" ? { color: "var(--ink-max)" } : null,
      props.color ? { color: props.color } : null,
      props.faceStyle,
    );
  return (
    <span
      style={plinth()}
      title={props.title}
      tabIndex={canFocus() ? 0 : undefined}
      role={canFocus() ? "button" : undefined}
      aria-pressed={canFocus() && props.held ? true : undefined}
      aria-disabled={props.disabled || undefined}
      onFocus={(e) => canFocus() && fp.onFocus(e)}
      onBlur={() => {
        if (!canFocus()) return;
        fp.onBlur();
        setDown(false);
      }}
      onKeyDown={keyDown}
      onKeyUp={keyUp}
      onMouseDown={() => !props.disabled && setDown(true)}
      onMouseUp={() => setDown(false)}
      onMouseEnter={() => setHover(true)}
      onMouseLeave={() => {
        setHover(false);
        setDown(false);
      }}
      onClick={() => !props.disabled && click()}
    >
      <span style={face()}>{props.children}</span>
    </span>
  );
}
