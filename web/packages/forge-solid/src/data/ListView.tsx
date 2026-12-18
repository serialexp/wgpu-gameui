// Port of components/data/ListView.jsx (Forge DS snapshot 1797569150-6948).
//
// Dense selectable list with its own drawn scrollbar (persistent overlay; rows clear it via --scroll-gutter). Selection is accent while the
// list has focus and a neutral held fill when it doesn't — so with two lists stacked, the one
// taking the arrow keys is obvious. items = [{ id, label, sub?, meta?, glyph?, mono?, disabled?, reason? }]
// Disabled rows are shown dimmed; they never hover, select, or open, and ↑/↓ skip them.
// Grouping: kind "header" rows (chevron · thumb · label · count) and kind "more" rows ("12 older") —
// both call onExpand(id) on click and are skipped by ↑/↓. The caller owns what's collapsed.
//
// Deviation: virtualised (docs/design/forge-web.md, "Performance"; the upstream .d.ts asks for it
// too). Only the rows in view, plus an overscan, are mounted; the arrow keys move over every row
// and scroll the selection into view through the row offsets. Rows carry listbox/option roles
// with aria-setsize/aria-posinset, so a reader still hears where it is in the whole list.

import { createMemo, createSignal, For, type JSX, mergeProps, type Ref, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { createVirtualWindow, type VirtualHandle } from "../foundation/virtual.ts";
import { Icon, renderGlyph } from "../keys/Icon.tsx";
import { ScrollArea } from "../layout/ScrollArea.tsx";
import { Thumb, type ThumbProps } from "./Thumb.tsx";

export interface ListItem {
  id: string;
  /** "header": group row (chevron, thumb, bold label, meta = count). "more": dim "12 older" row. Both call onExpand and are skipped by ↑/↓. */
  kind?: "header" | "more";
  /** header only */
  collapsed?: boolean;
  label: string;
  sub?: string;
  meta?: JSX.Element;
  glyph?: string;
  /** Leading tile (image/monogram/swatch/slot); replaces glyph. Sized 14, or 26 when twoLine. */
  thumb?: ThumbProps;
  mono?: boolean;
  disabled?: boolean;
  reason?: string;
}

/** Dense selectable list (a.k.a. list, list box, grouped list, session list): 22px rows (34px two-line), match highlight, focus-aware selection, keyboard nav, drawn overlay scrollbar. Optional group header and "N older" rows. Virtualized — the look is the same. */
export interface ListViewProps {
  /** `disabled`: dimmed, not selectable/openable, skipped by ↑/↓. `reason` becomes the row tooltip. */
  items: ListItem[];
  selected?: string;
  onSelect?: (id: string) => void;
  /** Header or "more" row clicked; ←/→ on a row collapses/expands its group. Caller rebuilds items. */
  onExpand?: (id: string) => void;
  /** Enter / double-click. */
  onOpen?: (id: string) => void;
  /** Search query — first match in each label is tinted accent. */
  highlight?: string;
  /** 34px rows with a mono `sub` line (path, id, preview). */
  twoLine?: boolean;
  /** Shown when items is empty — say what was searched: `No projects match "zz"`. */
  empty?: JSX.Element;
  /** Force focus look. Default: tracks real focus — accent when focused, neutral held fill when not. */
  focused?: boolean;
  style?: SxStyle;
  /** Receives `scrollToIndex` (index into `items`). */
  ref?: Ref<VirtualHandle>;
}

const HEADER_GAP = 4;
const MORE_H = 20;

function Hl(props: { text: string; q: string; sel: boolean }): JSX.Element {
  const at = () => (props.q ? props.text.toLowerCase().indexOf(props.q.toLowerCase()) : -1);
  return (
    <Show when={at() >= 0} fallback={props.text}>
      {props.text.slice(0, at())}
      <span
        style={sx(
          props.sel
            ? { fontWeight: 600, textDecoration: "underline", textUnderlineOffset: "2px" }
            : { color: "var(--accent-match)", fontWeight: 500 },
        )}
      >
        {props.text.slice(at(), at() + props.q.length)}
      </span>
      {props.text.slice(at() + props.q.length)}
    </Show>
  );
}

/** Row geometry and the per-row facts upstream recomputes by scanning back (zebra, option position). */
interface Layout {
  offsets: Float64Array;
  zebra: Uint8Array;
  pos: Int32Array;
  options: number;
}

export function ListView(rawProps: ListViewProps): JSX.Element {
  const props = mergeProps({ items: [] as ListItem[], highlight: "", twoLine: false, empty: "Nothing here" as JSX.Element }, rawProps);
  const [hov, setHov] = createSignal<string | null>(null);
  const [focusState, setFocus] = createSignal(false);
  const hasFocus = () => (props.focused != null ? props.focused : focusState());
  const rowH = () => (props.twoLine ? 34 : 22);
  let rows: HTMLDivElement | undefined;

  const layout = createMemo<Layout>(() => {
    const items = props.items;
    const n = items.length;
    const h = rowH();
    const offsets = new Float64Array(n + 1);
    const zebra = new Uint8Array(n);
    const pos = new Int32Array(n);
    let run = 0;
    let options = 0;
    for (let i = 0; i < n; i++) {
      const it = items[i];
      let hh = h;
      if (it.kind === "header") {
        hh = h + (i ? HEADER_GAP : 0);
        run = 0;
      } else if (it.kind === "more") {
        hh = MORE_H;
        run = 0;
      } else {
        zebra[i] = run % 2;
        run++;
        pos[i] = ++options;
      }
      offsets[i + 1] = offsets[i] + hh;
    }
    return { offsets, zebra, pos, options };
  });
  const win = createVirtualWindow({ el: () => rows, offsets: () => layout().offsets });
  const handle: VirtualHandle = { scrollToIndex: win.scrollToIndex };
  (props.ref as ((h: VirtualHandle) => void) | undefined)?.(handle);

  const key = (e: KeyboardEvent) => {
    const items = props.items;
    const i = items.findIndex((x) => x.id === props.selected);
    let n: number | null = null;
    const step = (d: number) => {
      let j = i < 0 ? (d > 0 ? -1 : items.length) : i;
      do j += d;
      while (j >= 0 && j < items.length && (items[j].disabled || items[j].kind));
      return j >= 0 && j < items.length ? j : null;
    };
    if (e.key === "ArrowDown") n = step(1);
    if (e.key === "ArrowUp") n = step(-1);
    if ((e.key === "ArrowDown" || e.key === "ArrowUp") && n == null) {
      e.preventDefault();
      return;
    }
    if ((e.key === "ArrowLeft" || e.key === "ArrowRight") && props.onExpand && i >= 0) {
      let h = i;
      while (h >= 0 && items[h].kind !== "header") h--;
      if (h >= 0 && (e.key === "ArrowLeft") !== !!items[h].collapsed) {
        e.preventDefault();
        props.onExpand(items[h].id);
      }
      return;
    }
    if (e.key === "Enter" && i >= 0 && props.onOpen) {
      props.onOpen(items[i].id);
      e.preventDefault();
      return;
    }
    if (n == null || !items[n]) return;
    e.preventDefault();
    props.onSelect?.(items[n].id);
    win.scrollToIndex(n);
  };

  const slice = createMemo(() => props.items.slice(win.start(), win.end()));
  const pad = "0 calc(9px + var(--scroll-gutter, 0px)) 0";

  return (
    <div
      tabIndex={0}
      role="listbox"
      onKeyDown={key}
      onFocus={() => setFocus(true)}
      onBlur={() => setFocus(false)}
      style={sx({ flex: 1, minHeight: 0, display: "flex", flexDirection: "column", outline: "none" }, props.style)}
    >
      <ScrollArea
        overlay
        height={0}
        style={{ height: "100%", flex: 1, border: "none", borderRadius: 0, background: "transparent", boxShadow: "none" }}
      >
        <Show when={props.items.length === 0}>
          <div
              style={sx({
                padding: "18px 12px",
                display: "flex",
                flexDirection: "column",
                alignItems: "center",
                gap: "6px",
                textAlign: "center",
              })}
            >
              <span style={sx({ display: "flex", color: "var(--ink-empty)" })}>
                <Icon name="magnifying-glass" size="var(--icon-empty)" />
              </span>
              <span style={sx({ fontSize: "11px", color: "var(--ink-dim)", textWrap: "pretty" })}>{props.empty}</span>
          </div>
        </Show>
        <div ref={rows} data-lv-scroll="" style={{ display: "flow-root" }}>
          <div style={{ height: `${layout().offsets[win.start()]}px` }} />
          <For each={slice()}>
            {(it, local) => {
              const i = () => win.start() + local();
              if (it.kind === "header") {
                const h = () => hov() === it.id;
                return (
                  <div
                    onMouseEnter={() => setHov(it.id)}
                    onMouseLeave={() => setHov(null)}
                    onMouseDown={(e) => {
                      e.preventDefault();
                      props.onExpand?.(it.id);
                    }}
                    style={sx({
                      display: "flex",
                      alignItems: "center",
                      gap: "6px",
                      height: `${rowH()}px`,
                      padding: `${pad} 5px`,
                      boxSizing: "border-box",
                      cursor: "default",
                      userSelect: "none",
                      marginTop: i() ? `${HEADER_GAP}px` : 0,
                      background: h() ? "var(--row-hover)" : "transparent",
                    })}
                  >
                    <span
                      style={sx({ width: "10px", flex: "none", textAlign: "center", fontSize: "8px", color: "var(--ink-muted)" })}
                    >
                      {it.collapsed ? "▸" : "▾"}
                    </span>
                    {it.thumb ? (
                      <span style={sx({ flex: "none", display: "flex" })}>
                        <Thumb size={14} {...it.thumb} />
                      </span>
                    ) : null}
                    <span
                      style={sx({
                        flex: 1,
                        minWidth: 0,
                        fontSize: "var(--text-menu)",
                        fontWeight: 600,
                        color: h() ? "var(--ink-value)" : "var(--ink-title)",
                        whiteSpace: "nowrap",
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                        textShadow: "var(--carve)",
                      })}
                    >
                      {it.label}
                    </span>
                    {it.meta != null ? (
                      <span
                        style={sx({
                          flex: "none",
                          fontFamily: "var(--font-mono)",
                          fontSize: "var(--text-meta)",
                          color: "var(--ink-caption)",
                        })}
                      >
                        {it.meta}
                      </span>
                    ) : null}
                  </div>
                );
              }
              if (it.kind === "more") {
                const h = () => hov() === it.id;
                return (
                  <div
                    onMouseEnter={() => setHov(it.id)}
                    onMouseLeave={() => setHov(null)}
                    onMouseDown={(e) => {
                      e.preventDefault();
                      props.onExpand?.(it.id);
                    }}
                    style={sx({
                      display: "flex",
                      alignItems: "center",
                      gap: "6px",
                      height: `${MORE_H}px`,
                      padding: `${pad} 21px`,
                      boxSizing: "border-box",
                      cursor: "default",
                      userSelect: "none",
                      background: h() ? "var(--row-hover)" : "transparent",
                    })}
                  >
                    <span
                      style={sx({
                        fontFamily: "var(--font-mono)",
                        fontSize: "var(--text-meta)",
                        color: h() ? "var(--ink-title)" : "var(--ink-dim)",
                      })}
                    >
                      {it.label}
                    </span>
                  </div>
                );
              }
              const off = !!it.disabled;
              const sel = () => it.id === props.selected && !off;
              const h = () => hov() === it.id && !off;
              const lit = () => sel() && hasFocus();
              const bg = () =>
                sel()
                  ? hasFocus()
                    ? "var(--accent)"
                    : "rgba(255,255,255,0.1)"
                  : h()
                    ? "var(--row-hover)"
                    : layout().zebra[i()]
                      ? "var(--row-zebra)"
                      : "transparent";
              const ink = () =>
                off ? "var(--ink-disabled)" : lit() ? "var(--ink-on-accent)" : sel() ? "var(--ink-max)" : "var(--ink-title)";
              const dim = () => (off ? "var(--ink-disabled-glyph)" : lit() ? "var(--ink-on-accent-2)" : "var(--ink-caption)");
              return (
                <div
                  role="option"
                  aria-selected={sel()}
                  aria-disabled={off || undefined}
                  aria-setsize={layout().options}
                  aria-posinset={layout().pos[i()]}
                  title={off && it.reason ? it.reason : undefined}
                  onMouseEnter={() => setHov(it.id)}
                  onMouseLeave={() => setHov(null)}
                  onMouseDown={() => !off && props.onSelect?.(it.id)}
                  onDblClick={() => !off && props.onOpen?.(it.id)}
                  style={sx({
                    display: "flex",
                    alignItems: "center",
                    gap: "7px",
                    height: `${rowH()}px`,
                    padding: `${pad} 9px`,
                    boxSizing: "border-box",
                    cursor: "default",
                    userSelect: "none",
                    background: bg(),
                    boxShadow: sel()
                      ? hasFocus()
                        ? "var(--row-select-inset)"
                        : "inset 0 1px 0 rgba(255,255,255,0.08), inset 0 -1px 0 rgba(0,0,0,0.3)"
                      : "none",
                  })}
                >
                  {it.thumb ? (
                    <span style={sx({ flex: "none", display: "flex", opacity: off ? 0.45 : 1 })}>
                      <Thumb size={props.twoLine ? 26 : 14} {...it.thumb} selected={lit()} />
                    </span>
                  ) : it.glyph ? (
                    <span
                      style={sx({
                        width: "10px",
                        flex: "none",
                        textAlign: "center",
                        fontSize: "10px",
                        color: off ? "var(--ink-disabled-glyph)" : lit() ? "var(--ink-on-accent-2)" : "var(--ink-muted)",
                      })}
                    >
                      {renderGlyph(it.glyph)}
                    </span>
                  ) : null}
                  <span style={sx({ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: "2px" })}>
                    <span
                      style={sx({
                        fontSize: "var(--text-menu)",
                        fontFamily: it.mono ? "var(--font-mono)" : "var(--font-sans)",
                        color: ink(),
                        fontWeight: sel() ? 500 : 400,
                        whiteSpace: "nowrap",
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                        textShadow: lit() ? "none" : "var(--carve)",
                      })}
                    >
                      {off ? it.label : <Hl text={it.label} q={props.highlight} sel={lit()} />}
                    </span>
                    {props.twoLine && it.sub ? (
                      <span
                        style={sx({
                          fontFamily: "var(--font-mono)",
                          fontSize: "var(--text-meta)",
                          color: dim(),
                          whiteSpace: "nowrap",
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                        })}
                      >
                        {it.sub}
                      </span>
                    ) : null}
                  </span>
                  {it.meta != null ? (
                    <span
                      style={sx({
                        flex: "none",
                        fontFamily: "var(--font-mono)",
                        fontSize: "var(--text-meta)",
                        color: dim(),
                        alignSelf: props.twoLine ? "flex-start" : "center",
                        marginTop: props.twoLine ? "5px" : 0,
                      })}
                    >
                      {it.meta}
                    </span>
                  ) : null}
                </div>
              );
            }}
          </For>
          <div style={{ height: `${layout().offsets[props.items.length] - layout().offsets[win.end()]}px` }} />
        </div>
      </ScrollArea>
    </div>
  );
}
