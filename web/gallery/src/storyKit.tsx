// Layout pieces shared by the stories: a captioned row of specimens.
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
