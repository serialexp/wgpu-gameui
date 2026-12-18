// Layout pieces shared by the stories: a captioned row of specimens, a viewport stage.
import type { JSX } from "solid-js";

/** A small mono caption over a row, as the upstream cards label theirs. */
export function Caption(props: { children: JSX.Element }): JSX.Element {
  return <span class="story-caption">{props.children}</span>;
}

/** A captioned grid of form fields, each column a field's width (fields fill their container). */
export function Fields(props: { caption?: string; children: JSX.Element }): JSX.Element {
  return (
    <div class="story-block">
      {props.caption ? <Caption>{props.caption}</Caption> : null}
      <div class="story-fields">{props.children}</div>
    </div>
  );
}

/** A captioned row of specimens. */
export function Row(props: { caption?: string; align?: "center" | "start"; children: JSX.Element }): JSX.Element {
  return (
    <div class="story-block">
      {props.caption ? <Caption>{props.caption}</Caption> : null}
      <div class="story-row" classList={{ "story-row-start": props.align === "start" }}>
        {props.children}
      </div>
    </div>
  );
}
/** A dark viewport backdrop for the viewport and HUD stories (positioned, clipped). */
export function stage(width: number, height: number): JSX.CSSProperties {
  return {
    position: "relative",
    width: `${width}px`,
    height: `${height}px`,
    overflow: "hidden",
    background: "var(--surface-viewport)",
    "font-family": "var(--font-sans)",
  };
}

/** The faint 48px grid the DS cards lay over a viewport. */
export const GRID: JSX.CSSProperties = {
  position: "absolute",
  inset: "0",
  "background-image":
    "linear-gradient(rgba(255,255,255,0.05) 1px, transparent 1px), linear-gradient(90deg, rgba(255,255,255,0.05) 1px, transparent 1px)",
  "background-size": "48px 48px",
  "mask-image": "radial-gradient(circle at 55% 55%, #000 30%, transparent 75%)",
};
