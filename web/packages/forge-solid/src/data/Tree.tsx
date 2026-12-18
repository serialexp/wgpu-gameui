// Port of components/data/Tree.jsx (Forge DS snapshot 1797569150-6948).
//
// Outliner tree. 22px rows, 11px indent per depth, caret for groups, eye at the right.
// nodes = [{ id, label, glyph, children?, disabled?, reason? }]
// Disabled rows are dimmed and never select; a disabled group still expands so its children stay reachable.
//
// Deviation: virtualised (docs/design/forge-web.md, "Performance"). The open nodes are flattened
// once per change and only the rows in view of whatever scrolls the tree are mounted. Rows carry
// tree/treeitem roles with aria-level, aria-setsize, aria-posinset and aria-expanded, so a
// reader hears the structure the unmounted rows would have given it.

import { createMemo, createSignal, For, type JSX, mergeProps, type Ref } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { createRowHeight, createVirtualWindow, uniformOffsets, type VirtualHandle } from "../foundation/virtual.ts";
import { Icon, renderGlyph } from "../keys/Icon.tsx";
import { Thumb, type ThumbProps } from "./Thumb.tsx";

export interface TreeNode {
  id: string;
  label: string;
  glyph?: string;
  /** 14px leading tile; replaces glyph. */
  thumb?: ThumbProps;
  children?: TreeNode[];
  /** Dimmed, never selects. A disabled group still expands. */
  disabled?: boolean;
  /** Row tooltip when disabled. */
  reason?: string;
}

/** Outliner tree, 22px rows. */
export interface TreeProps {
  nodes: TreeNode[];
  selected?: string;
  onSelect?: (id: string) => void;
  defaultOpen?: Record<string, boolean>;
  /** Right-edge ◉ visibility eye (outliner). Off for filesystem / non-scene trees. Default true. */
  visibility?: boolean;
  /** Receives `scrollToIndex` (index into the visible rows, top to bottom). */
  ref?: Ref<VirtualHandle>;
}

interface Flat {
  n: TreeNode;
  d: number;
  size: number;
  pos: number;
}

export function Tree(rawProps: TreeProps): JSX.Element {
  const props = mergeProps({ nodes: [] as TreeNode[], visibility: true }, rawProps);
  const [open, setOpen] = createSignal<Record<string, boolean>>({ ...(rawProps.defaultOpen ?? {}) });
  const [hov, setHov] = createSignal<string | null>(null);
  let box: HTMLDivElement | undefined;
  const flat = createMemo(() => {
    const out: Flat[] = [];
    const o = open();
    const walk = (list: TreeNode[], d: number) =>
      list.forEach((n, k) => {
        out.push({ n, d, size: list.length, pos: k + 1 });
        if (n.children && o[n.id]) walk(n.children, d + 1);
      });
    walk(props.nodes, 0);
    return out;
  });
  const rowH = createRowHeight(() => box, 22);
  const offsets = createMemo(() => uniformOffsets(flat().length, rowH()));
  const win = createVirtualWindow({ el: () => box, offsets });
  (props.ref as ((h: VirtualHandle) => void) | undefined)?.({ scrollToIndex: win.scrollToIndex });
  // The nodes themselves are the For keys, so opening a group keeps the mounted rows' elements;
  // each row reads its depth and position from `flat` by index.
  const slice = createMemo(() => flat().slice(win.start(), win.end()).map((f) => f.n));
  return (
    <div ref={box} role="tree">
      <div style={{ height: `${offsets()[win.start()]}px` }} />
      <For each={slice()}>
        {(n, local) => {
          const f = () => flat()[win.start() + local()];
          const off = !!n.disabled;
          const group = !!n.children;
          const sel = () => props.selected === n.id && !off;
          const h = () => hov() === n.id && !(off && !group);
          return (
            <div
              data-vrow=""
              role="treeitem"
              aria-level={f().d + 1}
              aria-setsize={f().size}
              aria-posinset={f().pos}
              aria-expanded={group ? !!open()[n.id] : undefined}
              aria-selected={sel()}
              aria-disabled={off || undefined}
              title={off && n.reason ? n.reason : undefined}
              onMouseEnter={() => setHov(n.id)}
              onMouseLeave={() => setHov(null)}
              onClick={() => {
                if (group) setOpen((o) => ({ ...o, [n.id]: !o[n.id] }));
                if (!off) props.onSelect?.(n.id);
              }}
              style={sx({
                display: "flex",
                alignItems: "center",
                gap: "5px",
                height: "var(--h-list-row)",
                padding: "0 calc(8px + var(--scroll-gutter, 0px)) 0 4px",
                cursor: off && !group ? "default" : "pointer",
                userSelect: "none",
                background: sel() ? "var(--accent)" : h() ? "var(--row-hover)" : "transparent",
                boxShadow: sel() ? "var(--row-select-inset)" : "none",
              })}
            >
              <span style={sx({ display: "block", width: `${f().d * 11}px`, flexShrink: 0 })} />
              <span style={sx({ width: "9px", fontSize: "7px", color: sel() ? "rgba(4,20,24,0.75)" : "var(--ink-caption)" })}>
                {group ? (open()[n.id] ? "▾" : "▸") : ""}
              </span>
              {n.thumb ? (
                <span style={sx({ display: "flex", opacity: off ? 0.45 : 1 })}>
                  <Thumb size={14} {...n.thumb} selected={sel()} />
                </span>
              ) : (
                <span
                  style={sx({
                    fontSize: "10px",
                    color: off ? "var(--ink-disabled-glyph)" : sel() ? "var(--ink-on-accent)" : "var(--ink-muted)",
                  })}
                >
                  {renderGlyph(n.glyph || (group ? "stack" : "file"))}
                </span>
              )}
              <span
                style={sx({
                  fontSize: "var(--text-menu)",
                  color: off ? "var(--ink-disabled)" : sel() ? "var(--ink-on-accent)" : "var(--ink-title)",
                  fontWeight: sel() ? 500 : 400,
                  whiteSpace: "nowrap",
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                })}
              >
                {n.label}
              </span>
              {props.visibility ? (
                <span
                  style={sx({
                    marginLeft: "auto",
                    display: "flex",
                    color: sel() ? "rgba(4,20,24,0.6)" : h() ? "var(--ink-muted)" : "var(--ink-empty)",
                  })}
                >
                  <Icon name="eye" size="var(--icon-row)" />
                </span>
              ) : null}
            </div>
          );
        }}
      </For>
      <div style={{ height: `${offsets()[flat().length] - offsets()[win.end()]}px` }} />
    </div>
  );
}
