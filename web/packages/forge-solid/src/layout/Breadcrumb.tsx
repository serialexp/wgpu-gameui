// Port of components/layout/Breadcrumb.jsx (Forge DS snapshot 1797569150-6948).

import { createSignal, Index, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** Path crumbs in a shallow well; last segment emphasised. */
export interface BreadcrumbProps {
  items: string[];
  onSelect?: (item: string, index: number) => void;
}

export function Breadcrumb(rawProps: BreadcrumbProps): JSX.Element {
  const props = mergeProps({ items: [] as string[] }, rawProps);
  const [hov, setHov] = createSignal<number | null>(null);
  return (
    <div
      style={sx({
        display: "flex",
        alignItems: "center",
        flexWrap: "wrap",
        gap: "2px",
        padding: "4px 6px",
        borderRadius: "var(--radius)",
        background: "rgba(0,0,0,0.36)",
        border: "1px solid var(--well-border)",
        boxShadow: "inset 0 2px 4px rgba(0,0,0,0.5), 0 1px 0 rgba(255,255,255,0.06)",
      })}
    >
      <Index each={props.items}>
        {(c, i) => {
          const last = () => i === props.items.length - 1;
          return (
            <span style={sx({ display: "flex", alignItems: "center" })}>
              <span
                onClick={() => props.onSelect?.(c(), i)}
                onMouseEnter={() => setHov(i)}
                onMouseLeave={() => setHov(null)}
                style={sx({
                  padding: "2px 6px",
                  borderRadius: "var(--radius)",
                  fontSize: "11px",
                  cursor: "pointer",
                  whiteSpace: "nowrap",
                  background: hov() === i ? "rgba(255,255,255,0.09)" : "transparent",
                  color: last() ? "var(--ink-value)" : "var(--ink-glyph)",
                  fontWeight: last() ? 500 : 400,
                })}
              >
                {c()}
              </span>
              <Show when={!last()}>
                <span style={sx({ padding: "0 1px", fontSize: "10px", color: "var(--ink-disabled-glyph)" })}>›</span>
              </Show>
            </span>
          );
        }}
      </Index>
    </div>
  );
}
