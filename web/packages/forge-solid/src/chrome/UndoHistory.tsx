// Port of components/chrome/UndoHistory.jsx (Forge DS snapshot 1797569150-6948).
//
// Undo stack as a dock list. Row 0 is the opened state; rows 1..n are steps. `index` = steps applied.
// Rows past index are the redo tail (dimmed); an accent cut sits under the current row.
// Click a row (or ↑/↓ while focused) to jump there — the app undoes/redoes to match.
// steps = [{ id, label, glyph?, target?, summary?, t?, n? }]   n = edits merged into one step by the app
//
// Deviation: virtualised (docs/design/forge-web.md, "Performance"). Rows are upstream's fixed 21px;
// only the rows in view of the list, plus the overscan, are mounted. The keys move over every row
// and the current row is scrolled into view (so `aria-activedescendant` always names a mounted
// row); options carry aria-setsize / aria-posinset.

import { createEffect, createMemo, createSignal, createUniqueId, For, type JSX, mergeProps, on } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { createVirtualWindow, uniformOffsets } from "../foundation/virtual.ts";
import { ringStyle, useFocusRing } from "../layout/focus.ts";
import { Icon, renderGlyph } from "../keys/Icon.tsx";
import { Key } from "../keys/Key.tsx";

export interface UndoStep {
  id: string;
  /** Command name, Title Case — same label as the palette: "Move", "Rename", "Paint Tiles". */
  label: string;
  /** Same glyph as the command, if it has one. */
  glyph?: string;
  /** What it acted on: "Bridge_A", "3 objects". */
  target?: string;
  /** Short result: "+2.50 m X", "→ Bridge_Main". */
  summary?: string;
  /** Timestamp (ms or Date). Shown on hover as clock time + relative. */
  t?: number | Date;
  /** Edits the app merged into this step (repeated nudges, a brush stroke). Shown as ×n. */
  n?: number;
}

/** Undo stack for a dock tab: current step, dimmed redo tail, saved point, click or ↑/↓ to jump. Linear — a new edit drops the redo tail. */
export interface UndoHistoryProps {
  steps?: UndoStep[];
  /** Steps applied; 0 = the opened state. Defaults to all. */
  index?: number;
  /** Index the file was last saved at; null when that state is gone from history. */
  savedAt?: number | null;
  /** Jump to an index — the app undoes or redoes until it matches. */
  onJump?: (index: number) => void;
  onClear?: () => void;
  /** Label of row 0. */
  base?: string;
  baseGlyph?: string;
  /** Clock for relative times (tests, previews). */
  now?: number;
  height?: number;
}

/** Upstream's row height. */
export const UNDO_ROW = 21;

const clock = (t: number | Date) => {
  const d = new Date(t);
  return Number.isNaN(d.getTime()) ? String(t) : d.toTimeString().slice(0, 8);
};
const ago = (t: number | Date, now: number) => {
  const s = Math.max(0, Math.round((now - new Date(t).getTime()) / 1000));
  return s < 45 ? "just now" : s < 3600 ? `${Math.round(s / 60)} min ago` : `${Math.round(s / 3600)} h ago`;
};

export function UndoHistory(rawProps: UndoHistoryProps): JSX.Element {
  const props = mergeProps(
    { steps: [] as UndoStep[], savedAt: null as number | null, base: "Opened", baseGlyph: "folder-open" },
    rawProps,
  );
  const uid = createUniqueId();
  const [hov, setHov] = createSignal<number | null>(null);
  const [focus, setFocus] = createSignal(false);
  const [ring, fp] = useFocusRing();
  let box: HTMLDivElement | undefined;
  let list: HTMLDivElement | undefined;
  const n = () => props.steps.length;
  const cur = () => Math.max(0, Math.min(n(), props.index ?? n()));
  const jump = (i: number) => {
    const j = Math.max(0, Math.min(n(), i));
    if (j !== cur()) props.onJump?.(j);
  };
  const rows = createMemo(() => [{ id: "__base", label: props.base, glyph: props.baseGlyph } as UndoStep].concat(props.steps));
  const offsets = createMemo(() => uniformOffsets(rows().length, UNDO_ROW));
  const win = createVirtualWindow({ el: () => list, offsets });
  const slice = createMemo(() => rows().slice(win.start(), win.end()));

  // Upstream's layout effect: keep the current row in view, 4px clear of the edge.
  createEffect(
    on([cur, n], () => {
      const b = box;
      if (!b) return;
      const top = offsets()[cur()];
      const bottom = top + UNDO_ROW;
      if (top < b.scrollTop) b.scrollTop = top - 4;
      else if (bottom > b.scrollTop + b.clientHeight) b.scrollTop = bottom - b.clientHeight + 4;
      win.measure();
    }),
  );

  const key = (e: KeyboardEvent) => {
    if (e.key === "ArrowUp") {
      e.preventDefault();
      jump(cur() - 1);
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      jump(cur() + 1);
    } else if (e.key === "Home") {
      e.preventDefault();
      jump(0);
    } else if (e.key === "End") {
      e.preventDefault();
      jump(n());
    }
  };
  const dirty = () => props.savedAt !== cur();
  const mono = { fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)" };

  return (
    <div
      style={sx({
        display: "flex",
        flexDirection: "column",
        height: props.height ? `${props.height}px` : "100%",
        minHeight: 0,
        fontFamily: "var(--font-sans)",
      })}
    >
      <div
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: "4px",
          padding: "4px 6px",
          flexShrink: 0,
          borderBottom: "1px solid rgba(0,0,0,0.5)",
          boxShadow: "var(--rule-hi)",
        })}
      >
        <Key tone="ghost" size={19} pad="0" title="Undo (Ctrl+Z)" disabled={cur() === 0} onClick={() => jump(cur() - 1)}>
          ↶
        </Key>
        <Key tone="ghost" size={19} pad="0" title="Redo (Ctrl+⇧+Z)" disabled={cur() === n()} onClick={() => jump(cur() + 1)}>
          ↷
        </Key>
        <span
          style={sx({
            ...mono,
            color: "var(--ink-caption)",
            marginLeft: "4px",
            whiteSpace: "nowrap",
            overflow: "hidden",
            textOverflow: "ellipsis",
          })}
        >
          {cur()} / {n()}
          {n() - cur() ? ` · ${n() - cur()} to redo` : ""}
        </span>
        <span style={{ flex: "1" }} />
        {dirty() ? (
          <span
            title={props.savedAt == null ? "The saved state is no longer in history" : "Differs from the saved file"}
            style={sx({ display: "flex", alignItems: "center", gap: "5px", ...mono, color: "var(--ink-muted)" })}
          >
            <span
              style={sx({
                width: "5px",
                height: "5px",
                borderRadius: "3px",
                background: "var(--accent-dirty)",
                boxShadow: "0 0 5px var(--accent-glow)",
              })}
            />
            unsaved
          </span>
        ) : null}
        {props.onClear ? (
          <Key tone="ghost" size={19} pad="0" title="Clear history" disabled={!n()} onClick={() => props.onClear?.()}>
            <Icon name="broom" size="var(--icon-key-sm)" />
          </Key>
        ) : null}
      </div>
      <div
        ref={box}
        tabIndex={0}
        role="listbox"
        aria-label="Undo history"
        aria-activedescendant={`${uid}-${cur()}`}
        onKeyDown={key}
        onFocus={(e) => {
          setFocus(true);
          fp.onFocus(e);
        }}
        onBlur={() => {
          setFocus(false);
          fp.onBlur();
        }}
        style={sx({
          flex: 1,
          minHeight: 0,
          overflowY: "auto",
          scrollbarWidth: "thin",
          outline: "none",
          ...ringStyle(ring()),
          outlineOffset: "-2px",
        })}
      >
        <div ref={list}>
          <div style={{ height: `${offsets()[win.start()]}px` }} />
          <For each={slice()}>
            {(r, local) => {
              const i = () => win.start() + local();
              const isCur = () => i() === cur();
              const ahead = () => i() > cur();
              const h = () => hov() === i();
              const tip = () =>
                [
                  r.t != null ? `${clock(r.t)} · ${ago(r.t, props.now ?? Date.now())}` : null,
                  r.n && r.n > 1 ? `${r.n} edits merged` : null,
                  ahead() ? "Click to redo to here" : i() < cur() ? "Click to undo to here" : null,
                ]
                  .filter(Boolean)
                  .join("\n");
              const onAccent = () => isCur() && focus();
              return (
                <div
                  id={`${uid}-${i()}`}
                  data-uh={i()}
                  role="option"
                  aria-selected={isCur()}
                  aria-setsize={rows().length}
                  aria-posinset={i() + 1}
                  title={tip() || undefined}
                  onMouseEnter={() => setHov(i())}
                  onMouseLeave={() => setHov(null)}
                  onMouseDown={() => jump(i())}
                  style={sx({
                    position: "relative",
                    display: "flex",
                    alignItems: "center",
                    gap: "7px",
                    height: `${UNDO_ROW}px`,
                    padding: "0 9px",
                    cursor: "default",
                    userSelect: "none",
                    background: isCur()
                      ? focus()
                        ? "var(--accent)"
                        : "rgba(255,255,255,0.1)"
                      : h()
                        ? "var(--row-hover)"
                        : i() % 2
                          ? "var(--row-zebra)"
                          : "transparent",
                    boxShadow: isCur()
                      ? focus()
                        ? "var(--row-select-inset)"
                        : "inset 0 1px 0 rgba(255,255,255,0.08), inset 0 -1px 0 rgba(0,0,0,0.3)"
                      : "none",
                  })}
                >
                  <span
                    style={sx({
                      width: "12px",
                      flex: "none",
                      textAlign: "center",
                      fontSize: "10px",
                      color: onAccent() ? "var(--ink-on-accent-2)" : ahead() ? "var(--ink-disabled-glyph)" : "var(--ink-glyph)",
                    })}
                  >
                    {renderGlyph(r.glyph || "·")}
                  </span>
                  <span
                    style={sx({
                      flex: "none",
                      maxWidth: "55%",
                      fontSize: "var(--text-menu)",
                      color: onAccent()
                        ? "var(--ink-on-accent)"
                        : isCur()
                          ? "var(--ink-max)"
                          : ahead()
                            ? "var(--ink-disabled)"
                            : i() === 0
                              ? "var(--ink-body-2)"
                              : "var(--ink-title)",
                      fontStyle: i() === 0 ? "italic" : "normal",
                      whiteSpace: "nowrap",
                      overflow: "hidden",
                      textOverflow: "ellipsis",
                      textShadow: onAccent() ? "none" : "var(--carve)",
                    })}
                  >
                    {r.label}
                  </span>
                  <span
                    style={sx({
                      flex: 1,
                      minWidth: 0,
                      ...mono,
                      color: onAccent() ? "var(--ink-on-accent-2)" : ahead() ? "var(--ink-disabled-glyph)" : "var(--ink-dim)",
                      whiteSpace: "nowrap",
                      overflow: "hidden",
                      textOverflow: "ellipsis",
                    })}
                  >
                    {[r.target, r.summary].filter(Boolean).join(" · ")}
                  </span>
                  {r.n && r.n > 1 ? (
                    <span
                      style={sx({
                        flex: "none",
                        padding: "0 5px",
                        borderRadius: "var(--radius-pill)",
                        background: onAccent() ? "rgba(0,0,0,0.18)" : "rgba(0,0,0,0.45)",
                        boxShadow: onAccent() ? "none" : "var(--chip-inset-neutral)",
                        ...mono,
                        fontSize: "9px",
                        color: onAccent() ? "var(--ink-on-accent)" : ahead() ? "var(--ink-disabled)" : "var(--ink-chip)",
                      })}
                    >
                      ×{r.n}
                    </span>
                  ) : null}
                  {props.savedAt === i() ? (
                    <span
                      title="Saved here"
                      style={sx({
                        flex: "none",
                        fontFamily: "var(--font-mono)",
                        fontSize: "8.5px",
                        letterSpacing: "0.1em",
                        textTransform: "uppercase",
                        color: onAccent() ? "var(--ink-on-accent-2)" : "var(--ink-caption)",
                      })}
                    >
                      saved
                    </span>
                  ) : null}
                  {isCur() && cur() < n() ? (
                    <span
                      data-uh-cut=""
                      style={sx({
                        position: "absolute",
                        left: 0,
                        right: 0,
                        bottom: "-1px",
                        height: "2px",
                        background: "var(--accent)",
                        boxShadow: "0 0 4px var(--accent-glow)",
                        zIndex: 1,
                        pointerEvents: "none",
                      })}
                    />
                  ) : null}
                </div>
              );
            }}
          </For>
          <div style={{ height: `${offsets()[rows().length] - offsets()[win.end()]}px` }} />
        </div>
      </div>
    </div>
  );
}
