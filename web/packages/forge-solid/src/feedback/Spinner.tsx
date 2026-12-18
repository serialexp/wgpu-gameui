// Port of components/feedback/Spinner.jsx (Forge DS snapshot 1797569150-6948).
import { type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** 16px busy ring with one accent edge. */
export interface SpinnerProps {
  size?: number;
}

export function Spinner(rawProps: SpinnerProps): JSX.Element {
  const props = mergeProps({ size: 16 }, rawProps);
  return (
    <span
      style={sx({
        display: "block",
        width: `${props.size}px`,
        height: `${props.size}px`,
        boxSizing: "border-box",
        borderRadius: "50%",
        border: "2px solid rgba(255,255,255,0.12)",
        borderTopColor: "var(--accent-tick)",
        animation: "var(--motion-spin)",
      })}
    />
  );
}
