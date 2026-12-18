// Port of components/mobile/ChipRail.jsx (Forge DS snapshot 1797569150-6948).
//
// One scrolling row of FilterChips — replaces stacked/wrapping chip rows on touch. "All" (optional)
// is exclusive: picking it clears the rest, clearing the rest selects it. Edges fade where the rail
// scrolls on. Items carry an optional swatch and a mono figure (count, total).

import { createEffect, createMemo, createSignal, For, type JSX, mergeProps, on, onCleanup, onMount } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { FilterChip } from "../keys/FilterChip.tsx";

export interface ChipRailItem {
  id: string;
  label: JSX.Element;
  /** Small square before the label — series colour. */
  swatch?: string;
  /** Mono figure after the label — count, total. */
  figure?: JSX.Element;
}

/** One horizontally scrolling row of FilterChips (a.k.a. chip rail, filter bar, scope chips). Replaces wrapping chip rows on touch. Optional exclusive "All". */
export interface ChipRailProps {
  items: ChipRailItem[];
  /** multi: array of ids ([] = All). single: id or null (= All). */
  value?: string[] | string | null;
  // biome-ignore lint/suspicious/noExplicitAny: upstream's `.d.ts` types it `any` (string[] in multi, string | null in single).
  onChange?: (v: any) => void;
  /** Default true. */
  multi?: boolean;
  /** Label of the exclusive first chip; false to omit. Default "All". Selecting every item collapses back to All. */
  all?: string | false;
  /** Side padding in px, also the scroll-snap inset. Default 16. */
  inset?: number;
}

export function ChipRail(rawProps: ChipRailProps): JSX.Element {
  const props = mergeProps({ multi: true, all: "All" as string | false, inset: 16 }, rawProps);
  const items = createMemo(() => props.items ?? []);
  const sel = (): string[] => {
    const v = props.value;
    return Array.isArray(v) ? v : v == null ? [] : [v];
  };
  let el: HTMLDivElement | undefined;
  const [edge, setEdge] = createSignal({ l: false, r: false });
  const upd = () => {
    if (!el) return;
    setEdge({ l: el.scrollLeft > 2, r: el.scrollLeft + el.clientWidth < el.scrollWidth - 2 });
  };
  onMount(() => {
    if (!el || typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(upd);
    ro.observe(el);
    onCleanup(() => ro.disconnect());
  });
  // Upstream re-measures when the item count changes: the rail can overflow without resizing.
  createEffect(on(() => items().length, upd));

  const pick = (id: string | null, isOn: boolean) => {
    const onChange = props.onChange;
    if (!onChange) return;
    if (!props.multi) return onChange(isOn ? id : props.all ? null : id);
    if (id === null) return onChange([]);
    const next = isOn ? [...sel(), id] : sel().filter((x) => x !== id);
    onChange(next.length === items().length && props.all ? [] : next);
  };
  const fade = () =>
    `${edge().l ? "transparent 0, #000 28px" : "#000 0"}, ${edge().r ? "#000 calc(100% - 28px), transparent 100%" : "#000 100%"}`;
  const chip = (
    id: string | null,
    label: JSX.Element,
    swatch: string | undefined,
    figure: JSX.Element | undefined,
    isOn: () => boolean,
  ) => (
    <FilterChip on={isOn()} onChange={(v) => pick(id, v)}>
      <span style={sx({ display: "inline-flex", alignItems: "center", gap: "6px", whiteSpace: "nowrap" })}>
        {swatch ? (
          <span
            style={sx({
              width: "8px",
              height: "8px",
              borderRadius: "2px",
              background: swatch,
              boxShadow: "0 0 0 1px rgba(0,0,0,0.6)",
              flex: "none",
            })}
          />
        ) : null}
        <span>{label}</span>
        {figure != null ? (
          <span style={sx({ fontFamily: "var(--font-mono)", fontSize: "0.92em", opacity: 0.72 })}>{figure}</span>
        ) : null}
      </span>
    </FilterChip>
  );
  return (
    <div
      ref={el}
      onScroll={upd}
      role="group"
      style={sx({
        display: "flex",
        alignItems: "center",
        gap: "4px",
        overflowX: "auto",
        scrollbarWidth: "none",
        padding: `0 ${props.inset}px`,
        scrollPaddingInline: `${props.inset}px`,
        WebkitMaskImage: `linear-gradient(90deg, ${fade()})`,
        maskImage: `linear-gradient(90deg, ${fade()})`,
      })}
    >
      {props.all ? chip(null, props.all, undefined, undefined, () => sel().length === 0) : null}
      <For each={items()}>{(it) => chip(it.id, it.label, it.swatch, it.figure, () => sel().includes(it.id))}</For>
    </div>
  );
}
