import React from "react";
import { Icon, renderGlyph } from "../keys/Icon.jsx";
import { ScrollArea } from "../layout/ScrollArea.jsx";
import { Thumb } from "./Thumb.jsx";

function Hl({ text, q, sel }) {
  if (!q) return text;
  const i = text.toLowerCase().indexOf(q.toLowerCase());
  if (i < 0) return text;
  return <React.Fragment>{text.slice(0, i)}<span style={sel ? { fontWeight: 600, textDecoration: "underline", textUnderlineOffset: "2px" } : { color: "var(--accent-match)", fontWeight: 500 }}>{text.slice(i, i + q.length)}</span>{text.slice(i + q.length)}</React.Fragment>;
}

// Dense selectable list with its own drawn scrollbar (persistent overlay; rows clear it via --scroll-gutter). Selection is accent while the
// list has focus and a neutral held fill when it doesn't — so with two lists stacked, the one
// taking the arrow keys is obvious. items = [{ id, label, sub?, meta?, glyph?, mono?, disabled?, reason? }]
// Disabled rows are shown dimmed; they never hover, select, or open, and ↑/↓ skip them.
// Grouping: kind "header" rows (chevron · thumb · label · count) and kind "more" rows ("12 older") —
// both call onExpand(id) on click and are skipped by ↑/↓. The caller owns what's collapsed.
export function ListView({ items = [], selected, onSelect, onOpen, onExpand, highlight = "", twoLine = false, empty = "Nothing here", focused, style }) {
  const [hov, setHov] = React.useState(null);
  const [focusState, setFocus] = React.useState(false);
  const hasFocus = focused != null ? focused : focusState;
  const box = React.useRef(null);
  const rowH = twoLine ? 34 : 22;
  const key = e => {
    const i = items.findIndex(x => x.id === selected);
    let n = null;
    const step = d => { let j = i < 0 ? (d > 0 ? -1 : items.length) : i; do { j += d; } while (j >= 0 && j < items.length && (items[j].disabled || items[j].kind)); return j >= 0 && j < items.length ? j : null; };
    if (e.key === "ArrowDown") n = step(1);
    if (e.key === "ArrowUp") n = step(-1);
    if ((e.key === "ArrowDown" || e.key === "ArrowUp") && n == null) { e.preventDefault(); return; }
    if ((e.key === "ArrowLeft" || e.key === "ArrowRight") && onExpand && i >= 0) {
      let h = i; while (h >= 0 && items[h].kind !== "header") h--;
      if (h >= 0 && (e.key === "ArrowLeft") !== !!items[h].collapsed) { e.preventDefault(); onExpand(items[h].id); }
      return;
    }
    if (e.key === "Enter" && i >= 0 && onOpen) { onOpen(items[i].id); e.preventDefault(); return; }
    if (n == null || !items[n]) return;
    e.preventDefault();
    onSelect && onSelect(items[n].id);
    const sc = box.current && box.current.querySelector("[data-lv-scroll]");
    const el = sc && sc.parentElement;
    const sp = el && el.scrollTop != null ? el : null;
    if (sp) { const top = n * rowH; if (top < sp.scrollTop) sp.scrollTop = top; else if (top + rowH > sp.scrollTop + sp.clientHeight) sp.scrollTop = top + rowH - sp.clientHeight; }
  };
  return (
    <div ref={box} tabIndex={0} onKeyDown={key} onFocus={() => setFocus(true)} onBlur={() => setFocus(false)}
      style={{ flex: 1, minHeight: 0, display: "flex", flexDirection: "column", outline: "none", ...style }}>
      <ScrollArea overlay height={0} style={{ height: "100%", flex: 1, border: "none", borderRadius: 0, background: "transparent", boxShadow: "none" }}>
        <div data-lv-scroll="">
          {items.length === 0 ? (
            <div style={{ padding: "18px 12px", display: "flex", flexDirection: "column", alignItems: "center", gap: "6px", textAlign: "center" }}>
              <span style={{ display: "flex", color: "var(--ink-empty)" }}><Icon name="magnifying-glass" size="var(--icon-empty)" /></span>
              <span style={{ fontSize: "11px", color: "var(--ink-dim)", textWrap: "pretty" }}>{empty}</span>
            </div>
          ) : items.map((it, i) => {
            if (it.kind === "header") {
              const h = hov === it.id;
              return (
                <div key={it.id} onMouseEnter={() => setHov(it.id)} onMouseLeave={() => setHov(null)} onMouseDown={e => { e.preventDefault(); onExpand && onExpand(it.id); }}
                  style={{ display: "flex", alignItems: "center", gap: "6px", height: rowH + "px", padding: "0 calc(9px + var(--scroll-gutter, 0px)) 0 5px", boxSizing: "border-box", cursor: "default", userSelect: "none",
                    marginTop: i ? "4px" : 0, background: h ? "var(--row-hover)" : "transparent" }}>
                  <span style={{ width: "10px", flex: "none", textAlign: "center", fontSize: "8px", color: "var(--ink-muted)" }}>{it.collapsed ? "▸" : "▾"}</span>
                  {it.thumb ? <span style={{ flex: "none", display: "flex" }}><Thumb size={14} {...it.thumb} /></span> : null}
                  <span style={{ flex: 1, minWidth: 0, fontSize: "var(--text-menu)", fontWeight: 600, color: h ? "var(--ink-value)" : "var(--ink-title)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", textShadow: "var(--carve)" }}>{it.label}</span>
                  {it.meta != null ? <span style={{ flex: "none", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-caption)" }}>{it.meta}</span> : null}
                </div>
              );
            }
            if (it.kind === "more") {
              const h = hov === it.id;
              return (
                <div key={it.id} onMouseEnter={() => setHov(it.id)} onMouseLeave={() => setHov(null)} onMouseDown={e => { e.preventDefault(); onExpand && onExpand(it.id); }}
                  style={{ display: "flex", alignItems: "center", gap: "6px", height: "20px", padding: "0 calc(9px + var(--scroll-gutter, 0px)) 0 21px", boxSizing: "border-box", cursor: "default", userSelect: "none", background: h ? "var(--row-hover)" : "transparent" }}>
                  <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: h ? "var(--ink-title)" : "var(--ink-dim)" }}>{it.label}</span>
                </div>
              );
            }
            let z = 0; for (let k = i - 1; k >= 0 && !items[k].kind; k--) z++;
            const off = !!it.disabled, sel = it.id === selected && !off, h = hov === it.id && !off;
            const bg = sel ? (hasFocus ? "var(--accent)" : "rgba(255,255,255,0.1)") : h ? "var(--row-hover)" : z % 2 ? "var(--row-zebra)" : "transparent";
            const ink = off ? "var(--ink-disabled)" : sel && hasFocus ? "var(--ink-on-accent)" : sel ? "var(--ink-max)" : "var(--ink-title)";
            const dim = off ? "var(--ink-disabled-glyph)" : sel && hasFocus ? "var(--ink-on-accent-2)" : "var(--ink-caption)";
            return (
              <div key={it.id} title={off && it.reason ? it.reason : undefined} onMouseEnter={() => setHov(it.id)} onMouseLeave={() => setHov(null)} onMouseDown={() => !off && onSelect && onSelect(it.id)} onDoubleClick={() => !off && onOpen && onOpen(it.id)}
                style={{ display: "flex", alignItems: "center", gap: "7px", height: rowH + "px", padding: "0 calc(9px + var(--scroll-gutter, 0px)) 0 9px", boxSizing: "border-box", cursor: "default", userSelect: "none",
                  background: bg, boxShadow: sel ? (hasFocus ? "var(--row-select-inset)" : "inset 0 1px 0 rgba(255,255,255,0.08), inset 0 -1px 0 rgba(0,0,0,0.3)") : "none" }}>
                {it.thumb ? <span style={{ flex: "none", display: "flex", opacity: off ? 0.45 : 1 }}><Thumb size={twoLine ? 26 : 14} {...it.thumb} selected={sel && hasFocus} /></span> : it.glyph ? <span style={{ width: "10px", flex: "none", textAlign: "center", fontSize: "10px", color: off ? "var(--ink-disabled-glyph)" : sel && hasFocus ? "var(--ink-on-accent-2)" : "var(--ink-muted)" }}>{renderGlyph(it.glyph)}</span> : null}
                <span style={{ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: "2px" }}>
                  <span style={{ fontSize: "var(--text-menu)", fontFamily: it.mono ? "var(--font-mono)" : "var(--font-sans)", color: ink, fontWeight: sel ? 500 : 400, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", textShadow: sel && hasFocus ? "none" : "var(--carve)" }}>
                    {off ? it.label : <Hl text={it.label} q={highlight} sel={sel && hasFocus} />}
                  </span>
                  {twoLine && it.sub ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: dim, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{it.sub}</span> : null}
                </span>
                {it.meta != null ? <span style={{ flex: "none", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: dim, alignSelf: twoLine ? "flex-start" : "center", marginTop: twoLine ? "5px" : 0 }}>{it.meta}</span> : null}
              </div>
            );
          })}
        </div>
      </ScrollArea>
    </div>
  );
}
