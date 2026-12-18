// Port of components/keys/FilterChip.jsx (Forge DS snapshot 1797569150-6948).
//
// A latching pill key: up when off, held down in the well when on. Multi-select.
// Touch: the pill is drawn at --h-filter-chip; the outer span pads the tap area out to --hit-min.

import type { JSX } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { isActivate, ringStyle, useFocusRing } from "../layout/focus.ts";

/** Multi-select latching pill — a key, not a tag. */
export interface FilterChipProps {
  on?: boolean;
  onChange?: (on: boolean) => void;
  children?: JSX.Element;
}

export function FilterChip(props: FilterChipProps): JSX.Element {
  const [ring, fp] = useFocusRing();
  const toggle = () => props.onChange?.(!props.on);
  return (
    <span
      onClick={toggle}
      tabIndex={0}
      role="button"
      aria-pressed={!!props.on}
      onFocus={fp.onFocus}
      onBlur={fp.onBlur}
      onKeyDown={(e) => {
        if (isActivate(e)) {
          e.preventDefault();
          toggle();
        }
      }}
      style={sx({
        display: "inline-flex",
        alignItems: "center",
        justifyContent: "center",
        minHeight: "var(--hit-min)",
        minWidth: "var(--hit-min)",
        // Deviation: upstream lets the chip shrink. Its minWidth replaces a flex item's automatic
        // min-width (its content), so in a row narrower than its chips (a ChipRail) each one
        // squeezed to --hit-min with its nowrap label spilling over the next chip.
        flexShrink: 0,
        outline: "none",
      })}
    >
      <span
        style={sx(
          {
            display: "inline-flex",
            alignItems: "center",
            boxSizing: "border-box",
            minHeight: "var(--h-filter-chip)",
            padding: "2px 9px 3px",
            borderRadius: "var(--radius-pill)",
            fontSize: "10.5px",
            cursor: "pointer",
            userSelect: "none",
            fontFamily: "var(--font-sans)",
            background: props.on
              ? "linear-gradient(180deg, var(--accent-chip-top), var(--accent-chip-bottom))"
              : "var(--key-face)",
            border: `1px solid rgba(0,0,0,${props.on ? 0.65 : 0.5})`,
            boxShadow: props.on
              ? "inset 0 2px 4px rgba(0,0,0,0.5), 0 1px 0 rgba(255,255,255,0.07)"
              : "inset 0 1px 0 rgba(255,255,255,0.2), 0 1px 0 rgba(0,0,0,0.45)",
            color: props.on ? "var(--accent-chip-ink)" : "var(--ink-icon)",
            textShadow: "0 -1px 0 rgba(0,0,0,0.6)",
          },
          ringStyle(ring()),
        )}
      >
        {props.children}
      </span>
    </span>
  );
}
