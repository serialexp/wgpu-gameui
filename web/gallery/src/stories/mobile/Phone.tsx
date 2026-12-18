// A phone-sized frame for the mobile stories, in touch density, as upstream's lists card draws one.
import type { JSX } from "solid-js";

export function Phone(props: { width?: number; height?: number; children: JSX.Element }): JSX.Element {
  return (
    <div
      data-density="touch"
      style={{
        position: "relative",
        width: `${props.width ?? 390}px`,
        "max-width": "100%",
        "box-sizing": "border-box",
        height: props.height ? `${props.height}px` : undefined,
        display: "flex",
        "flex-direction": "column",
        overflow: "hidden",
        "border-radius": "14px",
        border: "1px solid #000",
        "box-shadow": "0 0 0 1px #2a2f35",
        background: "var(--surface-app)",
        "font-family": "var(--font-sans)",
      }}
    >
      {props.children}
    </div>
  );
}

/** A plain strip of the frame, for specimens that are one bar. */
export function Strip(props: { width?: number; children: JSX.Element }): JSX.Element {
  return (
    <div
      data-density="touch"
      style={{
        width: `${props.width ?? 390}px`,
        "max-width": "100%",
        "box-sizing": "border-box",
        display: "flex",
        "flex-direction": "column",
        "border-radius": "4px",
        overflow: "hidden",
        border: "1px solid var(--edge-hard)",
      }}
    >
      {props.children}
    </div>
  );
}
