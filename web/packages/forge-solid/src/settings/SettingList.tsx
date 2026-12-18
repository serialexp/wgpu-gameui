// Port of components/settings/SettingList.jsx (Forge DS snapshot 1797569150-6948).
//
// SettingSection, SettingStatus, SettingField and SettingList: the pieces of a settings page that
// aren't typed rows.
//
// Deviation: SettingList keys its rows by `id` and calls `renderRow` / `renderEditor` once per
// entry (again only when its index changes), handing them a live view of the item: a property read
// on it tracks the current item with that id. Apps replace an item on every keystroke ("changes
// apply as you type"); React reconciles the editor in place, and Solid would otherwise remount it
// and lose the field's focus.

import {
  type Accessor,
  children,
  createMemo,
  createSignal,
  For,
  type JSX,
  mergeProps,
  Show,
  untrack,
} from "solid-js";
import { StatusDot, type StatusDotTone } from "../feedback/StatusDot.tsx";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { Switch } from "../forms/Switch.tsx";
import { Button } from "../keys/Button.tsx";
import { renderGlyph } from "../keys/Icon.tsx";
import { IconKey } from "../keys/IconKey.tsx";
import { Key } from "../keys/Key.tsx";

/** Section header for settings pages: 28px, mono caps, two-line edge; optional count, right-aligned action keys and a muted description line. */
export interface SettingSectionProps {
  title: JSX.Element;
  count?: JSX.Element;
  /** ~18px keys: `<Key tone="ghost" pad="0 8px" faceStyle={{ height: "18px" }}>Add Server</Key>`. */
  action?: JSX.Element;
  description?: JSX.Element;
  children?: JSX.Element;
}

// Section header used by SettingsPanel and by custom pages: 28px, 10px above, mono caps, two-line edge.
// `count` sits after the title in caption ink; a ~18px key in `action` gets 5px clear above and below.
export function SettingSection(props: SettingSectionProps): JSX.Element {
  const count = children(() => props.count);
  const action = children(() => props.action);
  const description = children(() => props.description);
  return (
    <div style={sx({ display: "flex", flexDirection: "column" })}>
      <div
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: "8px",
          height: "28px",
          boxSizing: "border-box",
          flex: "none",
          marginTop: "10px",
          boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.45), 0 1px 0 rgba(255,255,255,0.03)",
          fontFamily: "var(--font-mono)",
          fontSize: "9px",
          letterSpacing: "var(--track-section)",
          textTransform: "uppercase",
          color: "var(--ink-glyph)",
        })}
      >
        <span style={sx({ minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" })}>
          {props.title}
        </span>
        {count() != null ? <span style={sx({ color: "var(--ink-caption)" })}>{count()}</span> : null}
        {action() ? (
          <span
            style={sx({
              marginLeft: "auto",
              display: "flex",
              alignItems: "center",
              gap: "4px",
              textTransform: "none",
              letterSpacing: "normal",
              fontFamily: "var(--font-sans)",
            })}
          >
            {action()}
          </span>
        ) : null}
      </div>
      {description() ? (
        <span
          style={sx({
            padding: "7px 0 4px",
            fontSize: "10.5px",
            lineHeight: 1.45,
            color: "var(--ink-muted)",
            textWrap: "pretty",
          })}
        >
          {description()}
        </span>
      ) : null}
      {props.children}
    </div>
  );
}

const STATUS_INK: Record<string, string> = {
  ok: "var(--ink-muted)",
  idle: "var(--ink-muted)",
  running: "var(--ink-muted)",
  waiting: "var(--warn-soft-ink)",
  error: "var(--danger-hint)",
  off: "var(--ink-caption)",
};

/** One status line: 6px StatusDot · mono state word in the tone's ink · plain detail. */
export interface SettingStatusProps {
  /** StatusDot tone: ok · waiting · error · off · idle · running. Default "idle". */
  tone?: StatusDotTone;
  label?: JSX.Element;
  detail?: JSX.Element;
}

// One status line: 6px dot · mono state word in the tone's ink · plain detail. Used in list rows and editors.
// The dot sits in its own column (wrapped detail keeps a hanging indent) on a line box set in the label's font, and
// vertical-align: middle centres it on that font's x-height, so it lines up with lowercase words like "down".
export function SettingStatus(rawProps: SettingStatusProps): JSX.Element {
  const props = mergeProps({ tone: "idle" as StatusDotTone }, rawProps);
  const label = children(() => props.label);
  const detail = children(() => props.detail);
  const labelFont: SxStyle = { fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)" };
  return (
    <span
      style={sx({
        display: "flex",
        alignItems: "flex-start",
        gap: "6px",
        minWidth: 0,
        fontSize: "10.5px",
        lineHeight: "14px",
        color: STATUS_INK[props.tone] || STATUS_INK.idle,
      })}
    >
      <span style={sx({ flex: "none", ...(label() ? labelFont : null) })}>
        <span style={sx({ display: "inline-block", verticalAlign: "middle", lineHeight: 0 })}>
          <StatusDot tone={props.tone} size={6} pulse={false} />
        </span>
      </span>
      {label() ? <span style={sx({ flex: "none", ...labelFont })}>{label()}</span> : null}
      {detail() ? (
        <span style={sx({ minWidth: 0, color: "var(--ink-muted)", textWrap: "pretty" })}>{detail()}</span>
      ) : null}
    </span>
  );
}

/** A label + control cell pair for a SettingList editor (the editor is a 92px | 1fr grid). Errors replace the hint. */
export interface SettingFieldProps {
  label: JSX.Element;
  hint?: JSX.Element;
  error?: JSX.Element | JSX.Element[];
  children?: JSX.Element;
}

// A labelled cell pair inside a SettingList editor (92px label column). Errors replace the hint; both sit under the control.
export function SettingField(props: SettingFieldProps): JSX.Element {
  const errs = createMemo((): JSX.Element[] => {
    const e = props.error;
    return e == null ? [] : Array.isArray(e) ? e : [e];
  });
  const hint = children(() => props.hint);
  const hintText = {
    fontSize: "10.5px",
    lineHeight: 1.4,
    textWrap: "pretty",
  } as const;
  return (
    <>
      <span style={sx({ paddingTop: "4px", fontSize: "11px", color: "var(--ink-row)", textShadow: "var(--carve)" })}>
        {props.label}
      </span>
      <div style={sx({ display: "flex", flexDirection: "column", gap: "4px", minWidth: 0 })}>
        {props.children}
        <For each={errs()}>{(t) => <span style={sx({ ...hintText, color: "var(--danger-hint)" })}>{t}</span>}</For>
        {hint() && !errs().length ? <span style={sx({ ...hintText, color: "var(--ink-muted)" })}>{hint()}</span> : null}
      </div>
    </>
  );
}

function Slot(props: { at: "top" | "bottom" }): JSX.Element {
  return (
    <span
      data-setting-slot={props.at}
      style={sx({
        position: "absolute",
        left: 0,
        right: 0,
        [props.at]: "-1px",
        height: "2px",
        background: "var(--accent)",
        boxShadow: "0 0 6px var(--accent-glow)",
        zIndex: 2,
      })}
    />
  );
}

export interface SettingListItem {
  id: string;
  /** Present (boolean) → the row shows a Switch; false dims the summary to 45%. */
  on?: boolean;
  // biome-ignore lint/suspicious/noExplicitAny: upstream's open item shape; apps add their own fields.
  [key: string]: any;
}

/** Ordered, editable list for a settings page — servers, rules, language servers: order matters (first match wins) and each entry has more fields than one row holds. */
export interface SettingListProps {
  items: SettingListItem[];
  /** The summary column of a collapsed row — typically a title line, a mono detail line and a SettingStatus. Called once per entry with a live view of the item. */
  renderRow?: (item: SettingListItem, index: number) => JSX.Element;
  /** The editor body: SettingField pairs. Called once per opening with a live view of the item. */
  renderEditor?: (item: SettingListItem, index: number) => JSX.Element;
  /** Id of the entry open for editing (one at a time), or null. */
  editing?: string | null;
  /** Edit key, double-click on a row; called with null by Done when onDone is absent. */
  onEdit?: (id: string | null) => void;
  onDone?: (id: string) => void;
  onRemove?: (id: string) => void;
  onToggle?: (id: string, on: boolean) => void;
  /** Move the entry at `from` to index `to`. Drives the ⠿ drag grip (2px accent slot line) and the editor's ▲ ▼ keys. */
  onReorder?: (from: number, to: number) => void;
  /** Default true. */
  numbered?: boolean;
  /** Default true. */
  reorderable?: boolean;
  /** Caps title in the editor header: "editing" by default, e.g. "new server". */
  editTitle?: (item: SettingListItem, index: number) => string;
  /** Mono note in the editor footer: "changes apply as you type" by default. */
  editFooter?: (item: SettingListItem, index: number) => string;
  /** "Remove" by default; "Discard" for an entry that was never saved. */
  removeLabel?: (item: SettingListItem, index: number) => string;
  /** Shown when items is empty — usually an EmptyState. */
  empty?: JSX.Element;
}

/** A read-only view of the current item with `id`: every property read tracks `item()`. */
function liveItem(id: string, item: Accessor<SettingListItem | undefined>): SettingListItem {
  return new Proxy({ id } as SettingListItem, {
    get: (_t, k) => (k === "id" ? id : (item() as Record<string | symbol, unknown> | undefined)?.[k]),
    has: (_t, k) => k === "id" || k in (item() ?? {}),
    ownKeys: () => Reflect.ownKeys(item() ?? { id }),
    getOwnPropertyDescriptor: (_t, k) => {
      const it: object = item() ?? { id };
      return k in it ? { enumerable: true, configurable: true, value: Reflect.get(it, k) } : undefined;
    },
  });
}

// Ordered, editable list for a settings page: servers, rules, language servers — anything where order matters
// (first match wins) and each entry has more fields than one row can hold.
// Collapsed: ⠿ grip · number · your summary · switch · edit key. Editing: a sunken well with up/down keys,
// your SettingFields, and a footer with Remove and Done. Changes apply as they are typed — Done only closes.
export function SettingList(rawProps: SettingListProps): JSX.Element {
  const props = mergeProps(
    { items: [] as SettingListItem[], editing: null as string | null, numbered: true, reorderable: true },
    rawProps,
  );
  const [drag, setDrag] = createSignal<string | null>(null);
  const [slot, setSlot] = createSignal<number | null>(null);
  const canDrag = () => props.reorderable && !!props.onReorder;
  const ids = createMemo(() => props.items.map((x) => x.id), undefined, {
    equals: (a, b) => a.length === b.length && a.every((x, i) => x === b[i]),
  });
  const byId = createMemo(() => {
    const m = new Map<string, SettingListItem>();
    for (const it of props.items) m.set(it.id, it);
    return m;
  });
  const move = (from: number, to: number) => {
    if (to < 0 || to >= props.items.length || to === from) return;
    props.onReorder?.(from, to);
  };
  const end = () => {
    setDrag(null);
    setSlot(null);
  };
  const drop = (e: DragEvent) => {
    e.preventDefault();
    const from = props.items.findIndex((x) => x.id === drag());
    const s = slot();
    if (from >= 0 && s != null && s !== from && s !== from + 1) move(from, s > from ? s - 1 : s);
    end();
  };
  const cols = () => `${canDrag() ? "12px " : ""}${props.numbered ? "16px " : ""}minmax(0,1fr) auto 17px`;
  const mono = { fontFamily: "var(--font-mono)" } as const;
  return (
    <Show when={props.items.length} fallback={props.empty}>
      <div
        onDragOver={(e) => {
          if (drag() != null) e.preventDefault();
        }}
        onDrop={drop}
        style={sx({ display: "flex", flexDirection: "column" })}
      >
        <For each={ids()}>
          {(id, i) => {
            const item = () => byId().get(id);
            const live = liveItem(id, item);
            const open = () => props.editing === id;
            const off = () => item()?.on === false;
            const over = (e: DragEvent & { currentTarget: HTMLElement }) => {
              if (drag() == null) return;
              e.preventDefault();
              const r = e.currentTarget.getBoundingClientRect();
              const s = e.clientY < r.top + r.height / 2 ? i() : i() + 1;
              if (s !== slot()) setSlot(s);
            };
            const summary = createMemo(() => {
              const idx = i();
              const render = props.renderRow;
              return untrack(() => (render ? render(live, idx) : String(item()?.label || id)));
            });
            return (
              <div
                data-setting-entry={id}
                style={sx({ position: "relative", display: "flex", flexDirection: "column", opacity: drag() === id ? 0.35 : 1 })}
              >
                <Show when={drag() != null && slot() === i()}>
                  <Slot at="top" />
                </Show>
                <Show
                  when={open()}
                  fallback={
                    <div
                      draggable={canDrag() ? "true" : undefined}
                      onDragStart={(e) => {
                        if (!canDrag()) return;
                        if (e.dataTransfer) {
                          e.dataTransfer.effectAllowed = "move";
                          try {
                            e.dataTransfer.setData("text/plain", String(id));
                          } catch {
                            // Some hosts refuse setData outside a trusted drag; the drag state is ours anyway.
                          }
                        }
                        setDrag(id);
                        setSlot(null);
                      }}
                      onDragEnd={end}
                      onDragOver={over}
                      style={sx({
                        display: "grid",
                        gridTemplateColumns: cols(),
                        gap: "8px",
                        alignItems: "start",
                        padding: "7px 0",
                        boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.35)",
                      })}
                    >
                      {canDrag() ? (
                        <span
                          title="Drag to reorder"
                          style={sx({ paddingTop: "2px", fontSize: "12px", color: "var(--ink-dim)", cursor: "grab" })}
                        >
                          {renderGlyph("dots-six-vertical:bold", "12px")}
                        </span>
                      ) : null}
                      {props.numbered ? (
                        <span
                          style={sx({
                            ...mono,
                            paddingTop: "1px",
                            fontSize: "10px",
                            color: "var(--ink-caption)",
                            textAlign: "right",
                          })}
                        >
                          {i() + 1}
                        </span>
                      ) : null}
                      <div
                        onDblClick={() => props.onEdit?.(id)}
                        style={sx({ display: "flex", flexDirection: "column", gap: "3px", minWidth: 0, opacity: off() ? 0.45 : 1 })}
                      >
                        {summary()}
                      </div>
                      <span style={sx({ paddingTop: "1px" })}>
                        {props.onToggle && typeof item()?.on === "boolean" ? (
                          <Switch on={item()?.on} onChange={(v) => props.onToggle?.(id, v)} />
                        ) : null}
                      </span>
                      {props.onEdit ? (
                        <IconKey glyph="pencil-simple" size={17} tone="ghost" title="Edit" onClick={() => props.onEdit?.(id)} />
                      ) : (
                        <span />
                      )}
                    </div>
                  }
                >
                  <div
                    onDragOver={over}
                    style={sx({
                      display: "flex",
                      flexDirection: "column",
                      margin: "6px 0",
                      borderRadius: "var(--radius)",
                      background: "var(--well)",
                      border: "1px solid var(--well-border)",
                      boxShadow: "var(--well-inset-row)",
                    })}
                  >
                    <div
                      style={sx({
                        display: "flex",
                        alignItems: "center",
                        gap: "8px",
                        height: "24px",
                        padding: "0 6px 0 9px",
                        boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.45), 0 1px 0 rgba(255,255,255,0.03)",
                      })}
                    >
                      {props.numbered ? (
                        <span style={sx({ ...mono, fontSize: "10px", color: "var(--ink-caption)" })}>{i() + 1}</span>
                      ) : null}
                      <span
                        style={sx({
                          ...mono,
                          fontSize: "9px",
                          letterSpacing: "var(--track-section)",
                          textTransform: "uppercase",
                          color: "var(--ink-glyph)",
                        })}
                      >
                        {props.editTitle ? props.editTitle(live, i()) : "editing"}
                      </span>
                      <span style={sx({ flex: 1 })} />
                      {props.reorderable && props.onReorder ? (
                        <>
                          <IconKey
                            glyph="caret-up"
                            size={17}
                            tone="ghost"
                            title="Move up"
                            disabled={i() === 0}
                            onClick={() => move(i(), i() - 1)}
                          />
                          <IconKey
                            glyph="caret-down"
                            size={17}
                            tone="ghost"
                            title="Move down"
                            disabled={i() === props.items.length - 1}
                            onClick={() => move(i(), i() + 1)}
                          />
                        </>
                      ) : null}
                    </div>
                    <div
                      style={sx({
                        display: "grid",
                        gridTemplateColumns: "92px minmax(0,1fr)",
                        columnGap: "10px",
                        rowGap: "10px",
                        padding: "10px 10px 12px 9px",
                        alignItems: "start",
                      })}
                    >
                      {(() => {
                        const idx = i();
                        const render = props.renderEditor;
                        return untrack(() => (render ? render(live, idx) : null));
                      })()}
                    </div>
                    <div
                      style={sx({
                        display: "flex",
                        alignItems: "center",
                        gap: "6px",
                        padding: "6px 6px 6px 9px",
                        background: "rgba(0,0,0,0.18)",
                        boxShadow: "inset 0 1px 0 rgba(0,0,0,0.45)",
                      })}
                    >
                      {props.onRemove ? (
                        <Key tone="ghost" pad="2px 8px" fontSize={10.5} onClick={() => props.onRemove?.(id)}>
                          {props.removeLabel ? props.removeLabel(live, i()) : "Remove"}
                        </Key>
                      ) : null}
                      <span
                        style={sx({
                          ...mono,
                          flex: 1,
                          minWidth: 0,
                          fontSize: "var(--text-meta)",
                          color: "var(--ink-caption)",
                          textAlign: "right",
                          whiteSpace: "nowrap",
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                        })}
                      >
                        {props.editFooter ? props.editFooter(live, i()) : "changes apply as you type"}
                      </span>
                      <Button onClick={() => (props.onDone ? props.onDone(id) : props.onEdit?.(null))}>Done</Button>
                    </div>
                  </div>
                </Show>
                <Show when={drag() != null && i() === props.items.length - 1 && slot() === props.items.length}>
                  <Slot at="bottom" />
                </Show>
              </div>
            );
          }}
        </For>
      </div>
    </Show>
  );
}
