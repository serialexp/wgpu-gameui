import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";
import { Key } from "../keys/Key.jsx";
import { IconKey } from "../keys/IconKey.jsx";
import { Button } from "../keys/Button.jsx";
import { Switch } from "../forms/Switch.jsx";
import { StatusDot } from "../feedback/StatusDot.jsx";

// Section header used by SettingsPanel and by custom pages: 28px, 10px above, mono caps, two-line edge.
// `count` sits after the title in caption ink; a ~18px key in `action` gets 5px clear above and below.
export function SettingSection({ title, count, action, description, children }) {
  return (
    <div style={{ display: "flex", flexDirection: "column" }}>
      <div style={{ display: "flex", alignItems: "center", gap: "8px", height: "28px", boxSizing: "border-box", flex: "none", marginTop: "10px", boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.45), 0 1px 0 rgba(255,255,255,0.03)",
        fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-section)", textTransform: "uppercase", color: "var(--ink-glyph)" }}>
        <span style={{ minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{title}</span>
        {count != null ? <span style={{ color: "var(--ink-caption)" }}>{count}</span> : null}
        {action ? <span style={{ marginLeft: "auto", display: "flex", alignItems: "center", gap: "4px", textTransform: "none", letterSpacing: "normal", fontFamily: "var(--font-sans)" }}>{action}</span> : null}
      </div>
      {description ? <span style={{ padding: "7px 0 4px", fontSize: "10.5px", lineHeight: 1.45, color: "var(--ink-muted)", textWrap: "pretty" }}>{description}</span> : null}
      {children}
    </div>
  );
}

const STATUS_INK = { ok: "var(--ink-muted)", idle: "var(--ink-muted)", running: "var(--ink-muted)", waiting: "var(--warn-soft-ink)", error: "var(--danger-hint)", off: "var(--ink-caption)" };

// One status line: 6px dot · mono state word in the tone's ink · plain detail. Used in list rows and editors.
// The dot sits in its own column (wrapped detail keeps a hanging indent) on a line box set in the label's font, and
// vertical-align: middle centres it on that font's x-height, so it lines up with lowercase words like "down".
export function SettingStatus({ tone = "idle", label, detail }) {
  const labelFont = { fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)" };
  return (
    <span style={{ display: "flex", alignItems: "flex-start", gap: "6px", minWidth: 0, fontSize: "10.5px", lineHeight: "14px", color: STATUS_INK[tone] || STATUS_INK.idle }}>
      <span style={{ flex: "none", ...(label ? labelFont : null) }}><span style={{ display: "inline-block", verticalAlign: "middle", lineHeight: 0 }}><StatusDot tone={tone} size={6} pulse={false} /></span></span>
      {label ? <span style={{ flex: "none", ...labelFont }}>{label}</span> : null}
      {detail ? <span style={{ minWidth: 0, color: "var(--ink-muted)", textWrap: "pretty" }}>{detail}</span> : null}
    </span>
  );
}

// A labelled cell pair inside a SettingList editor (92px label column). Errors replace the hint; both sit under the control.
export function SettingField({ label, hint, error, children }) {
  const errs = error == null ? [] : Array.isArray(error) ? error : [error];
  return (
    <>
      <span style={{ paddingTop: "4px", fontSize: "11px", color: "var(--ink-row)", textShadow: "var(--carve)" }}>{label}</span>
      <div style={{ display: "flex", flexDirection: "column", gap: "4px", minWidth: 0 }}>
        {children}
        {errs.map((t, i) => <span key={i} style={{ fontSize: "10.5px", lineHeight: 1.4, color: "var(--danger-hint)", textWrap: "pretty" }}>{t}</span>)}
        {hint && !errs.length ? <span style={{ fontSize: "10.5px", lineHeight: 1.4, color: "var(--ink-muted)", textWrap: "pretty" }}>{hint}</span> : null}
      </div>
    </>
  );
}

const Slot = ({ at }) => <span style={{ position: "absolute", left: 0, right: 0, [at]: "-1px", height: "2px", background: "var(--accent)", boxShadow: "0 0 6px var(--accent-glow)", zIndex: 2 }} />;

// Ordered, editable list for a settings page: servers, rules, language servers — anything where order matters
// (first match wins) and each entry has more fields than one row can hold.
// Collapsed: ⠿ grip · number · your summary · switch · edit key. Editing: a sunken well with up/down keys,
// your SettingFields, and a footer with Remove and Done. Changes apply as they are typed — Done only closes.
export function SettingList({ items = [], renderRow, renderEditor, editing = null, onEdit, onDone, onRemove, onToggle, onReorder,
  numbered = true, reorderable = true, editTitle, editFooter, removeLabel, empty }) {
  const [drag, setDrag] = React.useState(null);
  const [slot, setSlot] = React.useState(null);
  const canDrag = reorderable && !!onReorder;
  const move = (from, to) => { if (to < 0 || to >= items.length || to === from) return; onReorder(from, to); };
  const end = () => { setDrag(null); setSlot(null); };
  const drop = e => {
    e.preventDefault();
    const from = items.findIndex(x => x.id === drag);
    if (from >= 0 && slot != null && slot !== from && slot !== from + 1) move(from, slot > from ? slot - 1 : slot);
    end();
  };
  const cols = (canDrag ? "12px " : "") + (numbered ? "16px " : "") + "minmax(0,1fr) auto 17px";
  if (!items.length) return empty || null;
  return (
    <div onDragOver={e => { if (drag != null) e.preventDefault(); }} onDrop={drop} style={{ display: "flex", flexDirection: "column" }}>
      {items.map((it, i) => {
        const open = editing === it.id;
        const over = e => { if (drag == null) return; e.preventDefault(); const r = e.currentTarget.getBoundingClientRect(); const s = e.clientY < r.top + r.height / 2 ? i : i + 1; if (s !== slot) setSlot(s); };
        const off = it.on === false;
        return (
          <div key={it.id} style={{ position: "relative", display: "flex", flexDirection: "column", opacity: drag === it.id ? 0.35 : 1 }}>
            {drag != null && slot === i ? <Slot at="top" /> : null}
            {open ? (
              <div onDragOver={over} style={{ display: "flex", flexDirection: "column", margin: "6px 0", borderRadius: "var(--radius)", background: "var(--well)", border: "1px solid var(--well-border)", boxShadow: "var(--well-inset-row)" }}>
                <div style={{ display: "flex", alignItems: "center", gap: "8px", height: "24px", padding: "0 6px 0 9px", boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.45), 0 1px 0 rgba(255,255,255,0.03)" }}>
                  {numbered ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--ink-caption)" }}>{i + 1}</span> : null}
                  <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-section)", textTransform: "uppercase", color: "var(--ink-glyph)" }}>{editTitle ? editTitle(it, i) : "editing"}</span>
                  <span style={{ flex: 1 }} />
                  {reorderable && onReorder ? <>
                    <IconKey glyph="caret-up" size={17} tone="ghost" title="Move up" disabled={i === 0} onClick={() => move(i, i - 1)} />
                    <IconKey glyph="caret-down" size={17} tone="ghost" title="Move down" disabled={i === items.length - 1} onClick={() => move(i, i + 1)} />
                  </> : null}
                </div>
                <div style={{ display: "grid", gridTemplateColumns: "92px minmax(0,1fr)", columnGap: "10px", rowGap: "10px", padding: "10px 10px 12px 9px", alignItems: "start" }}>
                  {renderEditor ? renderEditor(it, i) : null}
                </div>
                <div style={{ display: "flex", alignItems: "center", gap: "6px", padding: "6px 6px 6px 9px", background: "rgba(0,0,0,0.18)", boxShadow: "inset 0 1px 0 rgba(0,0,0,0.45)" }}>
                  {onRemove ? <Key tone="ghost" pad="2px 8px" fontSize={10.5} onClick={() => onRemove(it.id)}>{removeLabel ? removeLabel(it, i) : "Remove"}</Key> : null}
                  <span style={{ flex: 1, minWidth: 0, fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-caption)", textAlign: "right", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{editFooter ? editFooter(it, i) : "changes apply as you type"}</span>
                  <Button onClick={() => onDone ? onDone(it.id) : onEdit && onEdit(null)}>Done</Button>
                </div>
              </div>
            ) : (
              <div draggable={canDrag ? "true" : undefined} onDragStart={canDrag ? e => { e.dataTransfer.effectAllowed = "move"; try { e.dataTransfer.setData("text/plain", String(it.id)); } catch (_) {} setDrag(it.id); setSlot(null); } : undefined}
                onDragEnd={end} onDragOver={over}
                style={{ display: "grid", gridTemplateColumns: cols, gap: "8px", alignItems: "start", padding: "7px 0", boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.35)" }}>
                {canDrag ? <span title="Drag to reorder" style={{ paddingTop: "2px", fontSize: "12px", color: "var(--ink-dim)", cursor: "grab" }}>{renderGlyph("dots-six-vertical:bold", "12px")}</span> : null}
                {numbered ? <span style={{ paddingTop: "1px", fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--ink-caption)", textAlign: "right" }}>{i + 1}</span> : null}
                <div onDoubleClick={onEdit ? () => onEdit(it.id) : undefined} style={{ display: "flex", flexDirection: "column", gap: "3px", minWidth: 0, opacity: off ? 0.45 : 1 }}>{renderRow ? renderRow(it, i) : String(it.label || it.id)}</div>
                <span style={{ paddingTop: "1px" }}>{onToggle && typeof it.on === "boolean" ? <Switch on={it.on} onChange={v => onToggle(it.id, v)} /> : null}</span>
                {onEdit ? <IconKey glyph="pencil-simple" size={17} tone="ghost" title="Edit" onClick={() => onEdit(it.id)} /> : <span />}
              </div>
            )}
            {drag != null && i === items.length - 1 && slot === items.length ? <Slot at="bottom" /> : null}
          </div>
        );
      })}
    </div>
  );
}
