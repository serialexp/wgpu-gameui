// Port of components/feedback/StatusDot.jsx (Forge DS snapshot 1797569150-6948).
//
// Small lit dot for session / job state. Lit tones glow; active tones (running, waiting) breathe.
// off = empty socket. Reduced motion: no breathing.

import { type JSX, mergeProps, onMount, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";

export type StatusDotTone = "idle" | "running" | "waiting" | "ok" | "error" | "off";
type LitTone = Exclude<StatusDotTone, "off">;

const C: Record<LitTone, string> = {
  idle: "oklch(0.62 0.01 250)",
  running: "var(--accent-tick)",
  waiting: "oklch(0.8 0.14 var(--hue-warn))",
  ok: "var(--ok)",
  error: "oklch(0.68 0.17 var(--hue-danger))",
};
const G: Record<LitTone, string> = {
  idle: "transparent",
  running: "var(--accent-glow)",
  waiting: "oklch(0.8 0.14 var(--hue-warn) / 0.55)",
  ok: "var(--ok-glow)",
  error: "oklch(0.68 0.17 var(--hue-danger) / 0.55)",
};

// The breathing keyframes and their reduced-motion opt-out belong to this component, not to the
// token sheets, so it adds them to the document once, on first mount, as upstream does.
let injected = false;
function inject(): void {
  if (injected || typeof document === "undefined") return;
  injected = true;
  const s = document.createElement("style");
  s.textContent =
    "@keyframes forge-dot-breathe{0%,100%{opacity:1}50%{opacity:.45}}@media (prefers-reduced-motion:reduce){[data-forge-dot]{animation:none!important}}";
  document.head.appendChild(s);
}

/** Small lit status dot (a.k.a. status light, presence dot, LED). Session rows, tab headers, job lists. For a labelled tone glyph use StatusIcon. */
export interface StatusDotProps {
  /** running/waiting breathe by default. off = empty socket. */
  tone?: StatusDotTone;
  /** px. Default 7. */
  size?: number;
  /** Override breathing. */
  pulse?: boolean;
  /** Accessible label + tooltip, e.g. "Waiting for input". */
  title?: string;
}

export function StatusDot(rawProps: StatusDotProps): JSX.Element {
  const props = mergeProps({ tone: "idle" as StatusDotTone, size: 7 }, rawProps);
  onMount(inject);
  const breathe = () => (props.pulse != null ? props.pulse : props.tone === "running" || props.tone === "waiting");
  const lit = () => (props.tone in C ? (props.tone as LitTone) : "idle");
  const socket = () => (
    <span
      title={props.title}
      role={props.title ? "img" : undefined}
      aria-label={props.title}
      style={sx({
        display: "inline-block",
        flex: "none",
        width: `${props.size}px`,
        height: `${props.size}px`,
        boxSizing: "border-box",
        borderRadius: "50%",
        background: "var(--socket-fill)",
        border: "1px solid var(--socket-border)",
        boxShadow: "var(--socket-inset), var(--socket-rim)",
      })}
    />
  );
  return (
    <Show when={props.tone !== "off"} fallback={socket()}>
      <span
        title={props.title}
        role={props.title ? "img" : undefined}
        aria-label={props.title}
        data-forge-dot=""
        style={sx({
          display: "inline-block",
          flex: "none",
          width: `${props.size}px`,
          height: `${props.size}px`,
          borderRadius: "50%",
          background: C[lit()],
          boxShadow: `inset 0 1px 0 rgba(255,255,255,0.35), 0 0 0 1px rgba(0,0,0,0.55), 0 0 ${Math.round(props.size * 0.9)}px ${G[lit()]}`,
          animation: breathe() ? "forge-dot-breathe 1.6s ease-in-out infinite" : "none",
        })}
      />
    </Show>
  );
}
