// The upstream dialog cards' stage: a viewport-coloured box the inline dialog covers, labelled at
// the top left, with "Open again" once the dialog has closed.
import { Button } from "@aeolun/forge-solid";
import { type JSX, Show } from "solid-js";

export function Stage(props: {
  name: string;
  height?: number;
  width?: string;
  closed?: boolean;
  msg?: string;
  onReopen?: () => void;
  children: JSX.Element;
}): JSX.Element {
  return (
    <div
      style={{
        position: "relative",
        width: props.width ?? "100%",
        height: `${props.height ?? 300}px`,
        "border-radius": "var(--radius)",
        border: "1px solid var(--edge-hard)",
        background: "var(--surface-viewport)",
        overflow: "hidden",
      }}
    >
      <span
        style={{
          position: "absolute",
          top: "7px",
          left: "9px",
          "z-index": 1,
          "font-family": "var(--font-mono)",
          "font-size": "9px",
          "letter-spacing": "0.08em",
          "text-transform": "uppercase",
          color: "rgba(255,255,255,0.45)",
        }}
      >
        {props.name}
      </span>
      <Show when={props.closed} fallback={props.children}>
        <div
          style={{
            position: "absolute",
            inset: 0,
            display: "flex",
            "flex-direction": "column",
            "align-items": "center",
            "justify-content": "center",
            gap: "8px",
          }}
        >
          <span style={{ "font-family": "var(--font-mono)", "font-size": "10px", color: "var(--ink-caption)" }}>
            {props.msg}
          </span>
          <Button onClick={() => props.onReopen?.()}>Open again</Button>
        </div>
      </Show>
    </div>
  );
}

/** The cards' three-across (or two-across) grid of stages. */
export function Stages(props: { cols?: number; children: JSX.Element }): JSX.Element {
  return (
    <div
      style={{
        display: "grid",
        "grid-template-columns": `repeat(${props.cols ?? 3}, minmax(0, 1fr))`,
        gap: "10px",
        width: "100%",
      }}
    >
      {props.children}
    </div>
  );
}
