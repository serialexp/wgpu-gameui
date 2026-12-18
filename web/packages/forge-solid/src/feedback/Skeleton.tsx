// Port of components/feedback/Skeleton.jsx (Forge DS snapshot 1797569150-6948).
import { For, type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** Shimmering placeholder lines in a well. */
export interface SkeletonProps {
  lines?: string[];
}

export function Skeleton(rawProps: SkeletonProps): JSX.Element {
  const props = mergeProps({ lines: ["90%", "70%", "48%"] }, rawProps);
  return (
    <div
      style={sx({
        display: "flex",
        flexDirection: "column",
        gap: "6px",
        padding: "9px",
        borderRadius: "var(--radius)",
        background: "var(--well-deep)",
        border: "1px solid var(--edge-hard)",
        boxShadow: "inset 0 2px 5px rgba(0,0,0,0.6)",
      })}
    >
      <For each={props.lines}>
        {(w) => (
          <span
            style={sx({
              display: "block",
              height: "9px",
              width: w,
              borderRadius: "var(--radius)",
              background:
                "linear-gradient(90deg, rgba(255,255,255,0.05) 0%, rgba(255,255,255,0.12) 50%, rgba(255,255,255,0.05) 100%)",
              backgroundSize: "180px 100%",
              animation: "var(--motion-shimmer)",
            })}
          />
        )}
      </For>
    </div>
  );
}
