// Port of components/data/CountBubble.jsx (Forge DS snapshot 1797569150-6948).
//
// Round and lit from above (not sunken) — it reports an arriving quantity, not a resting state.

import type { JSX } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** Round raised notification count. */
export interface CountBubbleProps {
  count: number | string;
}

export function CountBubble(props: CountBubbleProps): JSX.Element {
  return (
    <span
      style={sx({
        display: "inline-flex",
        alignItems: "center",
        justifyContent: "center",
        minWidth: "17px",
        height: "17px",
        padding: "0 5px",
        boxSizing: "border-box",
        borderRadius: "var(--radius-pill)",
        fontFamily: "var(--font-mono)",
        fontSize: "9.5px",
        background: "linear-gradient(180deg, var(--danger-bubble-top), var(--danger-bubble-bottom))",
        border: "1px solid var(--rule)",
        boxShadow: "inset 0 1px 0 rgba(255,255,255,0.45), 0 1px 2px rgba(0,0,0,0.5)",
        color: "var(--danger-bubble-ink)",
        textShadow: "0 -1px 0 rgba(0,0,0,0.35)",
      })}
    >
      {props.count}
    </span>
  );
}
