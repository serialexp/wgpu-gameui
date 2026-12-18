// Port of components/hud/ItemSlot.jsx (Forge DS snapshot 1797569150-6948).
//
// Inventory / equipment slot: a square sunken well. Empty shows the slot's name (or glyph) in disabled ink;
// filled lifts slightly and shows the item icon or a 4-letter abbreviation, count bottom-right. Selected = accent edge.

import { createSignal, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { Icon } from "../keys/Icon.tsx";

export interface ItemSlotItem {
  name: string;
  short?: string;
  icon?: string;
  count?: number;
}

/** Square inventory / equipment slot. Empty: sunken well with the slot name or glyph in disabled ink. Filled: lifted, item icon or 4-letter abbreviation, count bottom-right. */
export interface ItemSlotProps {
  /** `icon` is a Phosphor name; otherwise `short` (or the first 4 letters of `name`) is shown. */
  item?: ItemSlotItem | null;
  /** Slot name for the empty state + tooltip, e.g. "Head". */
  slot?: string;
  /** Phosphor glyph for the empty state instead of the name. */
  slotIcon?: string;
  /** px. Default 40. */
  size?: number;
  selected?: boolean;
  disabled?: boolean;
  onClick?: () => void;
  title?: string;
}

/** Upper-cased label for an item without an icon: `short`, else the first four letters/digits of `name`. */
export function itemAbbrev(item: ItemSlotItem): string {
  return (item.short || item.name.replace(/[^A-Za-z0-9]/g, "").slice(0, 4)).toUpperCase();
}

/** Stack count as drawn: thousands collapse to "Nk". */
export function itemCount(n: number): string {
  return n > 999 ? `${Math.floor(n / 1000)}k` : String(n);
}

export function ItemSlot(rawProps: ItemSlotProps): JSX.Element {
  const props = mergeProps({ size: 40, selected: false, disabled: false }, rawProps);
  const [hot, setHot] = createSignal(false);
  const filled = () => !!props.item;
  const edge = () =>
    props.selected ? "var(--accent)" : hot() && !props.disabled ? "rgba(255,255,255,0.22)" : "var(--well-border)";
  const title = () => props.title || (props.item ? props.item.name : props.slot ? `${props.slot}: empty` : "Empty");
  const click = () => props.onClick?.();
  const count = () => props.item?.count ?? 0;
  return (
    <button
      type="button"
      disabled={props.disabled}
      onClick={click}
      title={title()}
      onMouseEnter={() => setHot(true)}
      onMouseLeave={() => setHot(false)}
      style={sx({
        position: "relative",
        width: `${props.size}px`,
        height: `${props.size}px`,
        flexShrink: 0,
        padding: 0,
        boxSizing: "border-box",
        cursor: props.disabled ? "default" : props.onClick ? "pointer" : "default",
        borderRadius: "var(--radius)",
        border: `1px solid ${edge()}`,
        outline: "none",
        opacity: props.disabled ? 0.45 : 1,
        background: filled()
          ? "linear-gradient(180deg, rgba(255,255,255,0.07), rgba(255,255,255,0.02)), var(--well)"
          : "var(--well)",
        boxShadow: props.selected
          ? "0 0 0 1px var(--accent-ring), 0 0 8px var(--accent-glow), var(--well-inset-row)"
          : filled()
            ? "inset 0 1px 0 rgba(255,255,255,0.08), 0 1px 0 rgba(255,255,255,0.05)"
            : "var(--well-inset)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        color: filled() ? "var(--ink-max)" : "var(--ink-disabled)",
      })}
    >
      <Show
        when={props.item}
        fallback={
          <Show
            when={props.slotIcon}
            fallback={
              <Show when={props.slot}>
                <span
                  style={sx({
                    fontFamily: "var(--font-mono)",
                    fontSize: "8px",
                    letterSpacing: "var(--track-caption)",
                    textTransform: "uppercase",
                  })}
                >
                  {props.slot?.slice(0, 4)}
                </span>
              </Show>
            }
          >
            <Icon name={props.slotIcon ?? ""} size={Math.round(props.size * 0.42)} style={{ opacity: 0.7 }} />
          </Show>
        }
      >
        {(item) => (
          <Show
            when={item().icon}
            fallback={
              <span
                style={sx({
                  fontFamily: "var(--font-mono)",
                  fontSize: `${Math.max(8, Math.round(props.size * 0.22))}px`,
                  letterSpacing: "0.04em",
                  fontWeight: 500,
                })}
              >
                {itemAbbrev(item())}
              </span>
            }
          >
            <Icon
              name={item().icon ?? ""}
              weight={props.selected ? "fill" : "regular"}
              size={Math.round(props.size * 0.5)}
            />
          </Show>
        )}
      </Show>
      <Show when={count() > 1}>
        <span
          style={sx({
            position: "absolute",
            right: "2px",
            bottom: "1px",
            fontFamily: "var(--font-mono)",
            fontSize: "9px",
            lineHeight: "10px",
            fontVariantNumeric: "tabular-nums",
            color: "var(--ink-value)",
            textShadow: "0 0 2px #000, 0 1px 1px #000",
          })}
        >
          {itemCount(count())}
        </span>
      </Show>
    </button>
  );
}
