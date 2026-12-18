// Port of components/feedback/Placeholder.jsx (Forge DS snapshot 1797569150-6948).
//
// Authoring stand-in: marks where real content goes. Static (Skeleton is the animated loading state).
// kind="image": hatched well with a crossed frame and a mono caption. kind="text": flat bars.

import { Index, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";

const W = ["100%", "92%", "97%", "64%", "88%", "76%"];

/** Static "content goes here" stand-in for images or text. Skeleton is the animated loading state. */
export interface PlaceholderProps {
  kind?: "image" | "text";
  /** Mono caps caption, e.g. "Preview · 320×180". "" hides it on images. */
  label?: string;
  width?: string | number;
  /** Image only. Omit to size by `ratio`. */
  height?: string | number;
  /** Image only. Default "16 / 9". */
  ratio?: string;
  /** Text only. Default 3; last line is short. */
  lines?: number;
  round?: boolean;
}

const CAPTION = {
  fontFamily: "var(--font-mono)",
  fontSize: "9px",
  letterSpacing: "0.08em",
  textTransform: "uppercase",
} as const;

export function Placeholder(rawProps: PlaceholderProps): JSX.Element {
  const props = mergeProps(
    { kind: "image" as const, width: "100%" as string | number, lines: 3, ratio: "16 / 9", round: false },
    rawProps,
  );
  const bars = () => Array.from({ length: props.lines }, (_, i) => i);
  const text = () => (
    <div
      role="img"
      aria-label={props.label || "Text placeholder"}
      style={sx({ width: props.width, display: "flex", flexDirection: "column", gap: "6px", padding: "2px 0" })}
    >
      {props.label ? <span style={sx({ ...CAPTION, color: "var(--ink-dim)" })}>{props.label}</span> : null}
      <Index each={bars()}>
        {(i) => (
          <span
            style={sx({
              height: "6px",
              width: i() === props.lines - 1 && props.lines > 1 ? "58%" : W[i() % W.length],
              borderRadius: "1px",
              background: "rgba(255,255,255,0.07)",
              boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.3)",
            })}
          />
        )}
      </Index>
    </div>
  );
  return (
    <Show when={props.kind !== "text"} fallback={text()}>
      <div
        role="img"
        aria-label={props.label || "Image placeholder"}
        style={sx({
          position: "relative",
          width: props.width,
          height: props.height,
          aspectRatio: props.height ? undefined : props.ratio,
          boxSizing: "border-box",
          overflow: "hidden",
          borderRadius: props.round ? "50%" : "var(--radius)",
          border: "1px dashed rgba(255,255,255,0.16)",
          background:
            "repeating-linear-gradient(135deg, rgba(255,255,255,0.035) 0 1px, transparent 1px 6px), var(--well-deep)",
          boxShadow: "var(--well-inset-tall)",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
        })}
      >
        <svg
          aria-hidden="true"
          width="100%"
          height="100%"
          preserveAspectRatio="none"
          style={{ position: "absolute", inset: "0" }}
        >
          <line x1="0" y1="0" x2="100%" y2="100%" stroke="rgba(255,255,255,0.06)" stroke-width="1" />
          <line x1="100%" y1="0" x2="0" y2="100%" stroke="rgba(255,255,255,0.06)" stroke-width="1" />
        </svg>
        {props.label !== "" ? (
          <span
            style={sx({
              ...CAPTION,
              position: "relative",
              padding: "2px 6px",
              borderRadius: "2px",
              background: "rgba(0,0,0,0.55)",
              color: "var(--ink-caption)",
              whiteSpace: "nowrap",
            })}
          >
            {props.label || "Image"}
          </span>
        ) : null}
      </div>
    </Show>
  );
}
