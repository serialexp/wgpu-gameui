// Port of components/chrome/DockPanel.jsx (Forge DS snapshot 1797569150-6948).
//
// Edge dock: 24px tab header, 21px zebra rows. rows = [{ glyph, label, meta?, warn?, mono? }]
// or pass children for a custom body.
//
// Deviation: `rows` are virtualised (docs/design/forge-web.md, "Performance"): an outliner's rows
// scale with the document, so only the rows in view of the dock body, plus the overscan, are
// mounted. The row height is read from a mounted row (`--h-panel-row`).

import { createMemo, createSignal, For, type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { createRowHeight, createVirtualWindow, uniformOffsets } from "../foundation/virtual.ts";
import { renderGlyph } from "../keys/Icon.tsx";

export type DockTab =
  | string
  | {
      id: string;
      /** Text, or an element (SettingsPanel adds a changed dot after the label). */
      label: JSX.Element;
      /** How many items the tab holds — small mono figure after the label. */
      count?: number | string;
    };

export interface DockRow {
  glyph?: string;
  label: string;
  meta?: string;
  warn?: boolean;
  mono?: boolean;
}

/** Edge dock panel: 24px tab header, 21px zebra rows. */
export interface DockPanelProps {
  tabs: DockTab[];
  value?: string;
  onTab?: (id: string) => void;
  rows?: DockRow[];
  children?: JSX.Element;
  width?: number;
  height?: number;
  onMaximize?: () => void;
  onClose?: () => void;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
  /** Tab mousedown — host starts a reorder / tear-off drag. */
  onTabDragStart?: (id: string, e: MouseEvent) => void;
  /** Tab currently being dragged — dims to 35% in place. */
  draggingTab?: string;
  /** Insertion index for a tab landing in the strip — draws the 2px accent slot line. */
  dropSlot?: number | null;
  /** Pointer is over the body — outlines it as a "dock as tab" target. */
  dropTarget?: boolean;
  /** Something undockable is over this dock — sinks the body and shows this reason. */
  dropRefused?: JSX.Element;
  /** Body copy when the dock has no tabs. */
  emptyHint?: string;
  dockRef?: (el: HTMLDivElement) => void;
  /** Space between dock tabs. Default var(--tab-gap) = 2px. */
  tabGap?: number | string;
  /** Left/right inset of the tab strip. Default var(--tab-strip-pad) = 4px. */
  tabInset?: number | string;
  /** Space left/right of each tab label. Default var(--tab-pad-x) = 10px. */
  tabPadding?: number | string;
}

const pxv = (v: number | string) => (typeof v === "number" ? `${v}px` : v);

function HeaderKey(props: { glyph: string; onClick: () => void; title: string }): JSX.Element {
  const [h, setH] = createSignal(false);
  return (
    <span
      title={props.title}
      onClick={() => props.onClick()}
      onMouseEnter={() => setH(true)}
      onMouseLeave={() => setH(false)}
      style={sx({
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        width: "var(--key-header)",
        height: "var(--key-header)",
        borderRadius: "var(--radius)",
        fontSize: "10px",
        cursor: "pointer",
        background: h() ? "#34383b" : "transparent",
        color: h() ? "var(--ink-value)" : "var(--ink-body-2)",
      })}
    >
      {renderGlyph(props.glyph)}
    </span>
  );
}

const Slot = () => (
  <span
    style={sx({
      flex: "none",
      width: "2px",
      height: "16px",
      margin: "0 -1.5px",
      position: "relative",
      zIndex: 1,
      background: "var(--accent-tick)",
      boxShadow: "0 0 7px var(--accent-glow)",
    })}
  />
);

/** Row height before one has layout (`--h-panel-row`). */
const ROW_FALLBACK = 21;

function DockRows(props: { rows: DockRow[] }): JSX.Element {
  let el: HTMLDivElement | undefined;
  const rowH = createRowHeight(() => el, ROW_FALLBACK);
  const offsets = createMemo(() => uniformOffsets(props.rows.length, rowH()));
  const win = createVirtualWindow({ el: () => el, offsets });
  const slice = createMemo(() => props.rows.slice(win.start(), win.end()));
  return (
    <div ref={el}>
      <div style={{ height: `${offsets()[win.start()]}px` }} />
      <For each={slice()}>
        {(r, local) => {
          const i = () => win.start() + local();
          return (
            <div
              data-vrow=""
              style={sx({
                display: "flex",
                alignItems: "center",
                gap: "6px",
                height: "var(--h-panel-row)",
                padding: "0 9px",
                background: i() % 2 ? "var(--row-zebra)" : "transparent",
              })}
            >
              {r.glyph != null ? (
                <span
                  style={sx({
                    width: "10px",
                    fontFamily: "var(--font-mono)",
                    fontSize: "10px",
                    color: "#6f7880",
                    textAlign: "center",
                  })}
                >
                  {renderGlyph(r.glyph)}
                </span>
              ) : null}
              <span
                style={sx({
                  flex: 1,
                  minWidth: 0,
                  fontSize: "11px",
                  color: "var(--ink-row)",
                  whiteSpace: "nowrap",
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                  fontFamily: r.mono ? "var(--font-mono)" : "var(--font-sans)",
                  textShadow: "var(--carve)",
                })}
              >
                {r.label}
              </span>
              {r.meta ? (
                <span
                  style={sx({
                    fontFamily: "var(--font-mono)",
                    fontSize: "9px",
                    color: r.warn ? "var(--warn-meta)" : "var(--ink-caption)",
                    whiteSpace: "nowrap",
                  })}
                >
                  {r.meta}
                </span>
              ) : null}
            </div>
          );
        }}
      </For>
      <div style={{ height: `${offsets()[props.rows.length] - offsets()[win.end()]}px` }} />
    </div>
  );
}

export function DockPanel(rawProps: DockPanelProps): JSX.Element {
  const props = mergeProps(
    { tabs: [] as DockTab[], dropSlot: null as number | null, dropTarget: false, emptyHint: "Drag a tab here" },
    rawProps,
  );
  const [hov, setHov] = createSignal<string | null>(null);
  const overlay: SxStyle = {
    position: "absolute",
    left: "3px",
    right: "3px",
    top: "calc(var(--h-dock-header) + 3px)",
    bottom: "3px",
    pointerEvents: "none",
    borderRadius: "var(--radius)",
  };
  return (
    <div
      ref={(el) => props.dockRef?.(el)}
      data-dock=""
      style={sx(
        {
          position: "relative",
          display: "flex",
          flexDirection: "column",
          width: props.width ? `${props.width}px` : undefined,
          height: props.height ? `${props.height}px` : undefined,
          minHeight: 0,
          background: "var(--surface-dock)",
          overflow: "hidden",
        },
        props.style,
      )}
    >
      <div
        data-dock-strip=""
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: props.tabGap != null ? pxv(props.tabGap) : "var(--tab-gap)",
          overflow: "hidden",
          height: "var(--h-dock-header)",
          padding: `0 ${props.tabInset != null ? pxv(props.tabInset) : "var(--tab-strip-pad)"}`,
          flexShrink: 0,
          boxSizing: "border-box",
          background: "var(--surface-dock-header)",
          borderBottom: "1px solid #0a0b0d",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.09), inset 0 -1px 0 rgba(255,255,255,0.02)",
        })}
      >
        <For each={props.tabs}>
          {(t, i) => {
            const id = typeof t === "string" ? t : t.id;
            const label = typeof t === "string" ? t : t.label;
            const count = typeof t === "string" ? undefined : t.count;
            const a = () => props.value === id;
            const h = () => hov() === id;
            return (
              <>
                {props.dropSlot === i() ? <Slot /> : null}
                <span
                  data-dock-tab={i()}
                  onClick={() => props.onTab?.(id)}
                  onMouseDown={(e) => props.onTabDragStart?.(id, e)}
                  onMouseEnter={() => setHov(id)}
                  onMouseLeave={() => setHov(null)}
                  style={sx({
                    display: "flex",
                    alignItems: "center",
                    gap: "5px",
                    flexShrink: 0,
                    whiteSpace: "nowrap",
                    height: "var(--h-chip)",
                    padding: `0 ${props.tabPadding != null ? pxv(props.tabPadding) : "var(--tab-pad-x)"}`,
                    boxSizing: "border-box",
                    borderRadius: "var(--radius)",
                    fontSize: "11px",
                    cursor: "pointer",
                    userSelect: "none",
                    background: a()
                      ? "linear-gradient(180deg, rgba(255,255,255,0.15), rgba(255,255,255,0.055))"
                      : h()
                        ? "rgba(255,255,255,0.07)"
                        : "transparent",
                    border: `1px solid ${a() ? "rgba(0,0,0,0.5)" : "transparent"}`,
                    boxShadow: a() ? "var(--tab-active-inset)" : "none",
                    color: a() ? "var(--ink-max)" : "var(--ink-tab)",
                    textShadow: "var(--carve)",
                    opacity: props.draggingTab === id ? 0.35 : 1,
                  })}
                >
                  {label}
                  {count != null ? (
                    <span
                      style={sx({
                        fontFamily: "var(--font-mono)",
                        fontSize: "var(--text-caption)",
                        fontVariantNumeric: "tabular-nums",
                        textShadow: "none",
                        color: a() ? "var(--ink-2)" : "var(--ink-dim)",
                      })}
                    >
                      {count}
                    </span>
                  ) : null}
                </span>
              </>
            );
          }}
        </For>
        {props.dropSlot != null && props.dropSlot >= props.tabs.length ? <Slot /> : null}
        <span style={sx({ marginLeft: "auto", display: "flex", gap: "1px" })}>
          {props.onMaximize ? <HeaderKey glyph="⤢" onClick={() => props.onMaximize?.()} title="Maximize" /> : null}
          {props.onClose ? <HeaderKey glyph="×" onClick={() => props.onClose?.()} title="Close" /> : null}
        </span>
      </div>
      <div style={sx({ flex: 1, minHeight: 0, overflowY: "auto", scrollbarWidth: "none" })}>
        <Show
          when={props.rows}
          fallback={
            <Show
              when={props.tabs.length}
              fallback={
                <div
                  style={sx({
                    height: "100%",
                    minHeight: "90px",
                    display: "flex",
                    flexDirection: "column",
                    alignItems: "center",
                    justifyContent: "center",
                    gap: "8px",
                    color: "var(--ink-dim)",
                    fontSize: "11px",
                  })}
                >
                  <span style={sx({ fontSize: "20px", color: "var(--ink-empty)" })}>◫</span>
                  {props.emptyHint}
                </div>
              }
            >
              {props.children}
            </Show>
          }
        >
          {(rows) => <DockRows rows={rows()} />}
        </Show>
      </div>
      <Show when={props.dropTarget}>
        <div
          style={sx({
            ...overlay,
            border: "1px solid var(--accent)",
            background: "oklch(0.74 0.11 var(--hue-accent) / 0.07)",
            boxShadow: "inset 0 0 14px oklch(0.74 0.11 var(--hue-accent) / 0.16)",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
          })}
        >
          <span
            style={sx({
              fontFamily: "var(--font-mono)",
              fontSize: "var(--text-caption)",
              letterSpacing: "var(--track-section)",
              textTransform: "uppercase",
              color: "var(--accent)",
            })}
          >
            dock as tab
          </span>
        </div>
      </Show>
      <Show when={props.dropRefused}>
        <div
          style={sx({
            ...overlay,
            border: "1px solid var(--ink-disabled-key)",
            background: "var(--surface-dock-opaque)",
            boxShadow: "var(--well-inset-tall)",
            display: "flex",
            flexDirection: "column",
            alignItems: "center",
            gap: "4px",
            paddingTop: "14px",
            boxSizing: "border-box",
          })}
        >
          <span
            style={sx({
              fontFamily: "var(--font-mono)",
              fontSize: "var(--text-caption)",
              letterSpacing: "var(--track-section)",
              textTransform: "uppercase",
              color: "var(--ink-body-2)",
            })}
          >
            can't dock
          </span>
          <span style={sx({ fontSize: "10.5px", color: "var(--ink-dim)", textAlign: "center", padding: "0 10px" })}>
            {props.dropRefused}
          </span>
        </div>
      </Show>
    </div>
  );
}
