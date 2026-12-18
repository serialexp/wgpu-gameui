// Port of components/layout/SegmentedTabs.jsx (Forge DS snapshot 1797569150-6948).
//
// Tabs as latching keys in a well. The active tab is held down.

import { For, type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { Key } from "../keys/Key.tsx";

export type SegmentedTab = string | { id: string; label: string };

/** Tabs as latching keys in a well. */
export interface SegmentedTabsProps {
  tabs: SegmentedTab[];
  value?: string;
  onChange?: (id: string) => void;
  /** Space left/right of each label. Default var(--tab-pad-x) = 10px (was 0). */
  tabPadding?: number | string;
}

export function SegmentedTabs(rawProps: SegmentedTabsProps): JSX.Element {
  const props = mergeProps({ tabs: [] as SegmentedTab[] }, rawProps);
  const padX = () =>
    props.tabPadding != null
      ? typeof props.tabPadding === "number"
        ? `${props.tabPadding}px`
        : props.tabPadding
      : "var(--tab-pad-x)";
  return (
    <div
      style={sx({
        display: "flex",
        gap: "3px",
        padding: "2px",
        borderRadius: "var(--radius-panel)",
        background: "rgba(0,0,0,0.5)",
        border: "1px solid var(--well-border)",
        boxShadow: "inset 0 2px 4px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.06)",
      })}
    >
      <For each={props.tabs}>
        {(t) => {
          const id = typeof t === "string" ? t : t.id;
          const label = typeof t === "string" ? t : t.label;
          return (
            <Key flex hollow held={props.value === id} pad={`5px ${padX()}`} onClick={() => props.onChange?.(id)}>
              {label}
            </Key>
          );
        }}
      </For>
    </div>
  );
}
