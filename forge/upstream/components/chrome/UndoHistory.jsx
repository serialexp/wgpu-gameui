import React from "react";
import { Icon, renderGlyph } from "../keys/Icon.jsx";
import { Key } from "../keys/Key.jsx";
import { useFocusRing, ringStyle } from "../layout/focus.js";

const clock = t => { const d = new Date(t); return isNaN(d) ? String(t) : d.toTimeString().slice(0, 8); };
const ago = (t, now) => { const s = Math.max(0, Math.round((now - new Date(t)) / 1000)); return s < 45 ? "just now" : s < 3600 ? Math.round(s / 60) + " min ago" : Math.round(s / 3600) + " h ago"; };

// Undo stack as a dock list. Row 0 is the opened state; rows 1..n are steps. `index` = steps applied.
// Rows past index are the redo tail (dimmed); an accent cut sits under the current row.
// Click a row (or ↑/↓ while focused) to jump there — the app undoes/redoes to match.
// steps = [{ id, label, glyph?, target?, summary?, t?, n? }]   n = edits merged into one step by the app
export function UndoHistory({ steps = [], index = steps.length, savedAt = null, onJump, onClear, base = "Opened", baseGlyph = "folder-open", now, height }) {
  const [hov, setHov] = React.useState(null);
  const [focus, setFocus] = React.useState(false);
  const [ring, fp] = useFocusRing();
  const box = React.useRef(null);
  const n = steps.length, cur = Math.max(0, Math.min(n, index));
  const jump = i => { i = Math.max(0, Math.min(n, i)); if (i !== cur && onJump) onJump(i); };
  const T = now ?? Date.now();

  React.useLayoutEffect(() => {
    const b = box.current, el = b && b.querySelector('[data-uh="' + cur + '"]');
    if (!el) return;
    if (el.offsetTop < b.scrollTop) b.scrollTop = el.offsetTop - 4;
    else if (el.offsetTop + el.offsetHeight > b.scrollTop + b.clientHeight) b.scrollTop = el.offsetTop + el.offsetHeight - b.clientHeight + 4;
  }, [cur, n]);

  const key = e => {
    if (e.key === "ArrowUp") { e.preventDefault(); jump(cur - 1); }
    else if (e.key === "ArrowDown") { e.preventDefault(); jump(cur + 1); }
    else if (e.key === "Home") { e.preventDefault(); jump(0); }
    else if (e.key === "End") { e.preventDefault(); jump(n); }
  };
  const dirty = savedAt !== cur;
  const rows = [{ id: "__base", label: base, glyph: baseGlyph }].concat(steps);
  const mono = { fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)" };

  return (
    <div style={{ display: "flex", flexDirection: "column", height: height ? height + "px" : "100%", minHeight: 0, fontFamily: "var(--font-sans)" }}>
      <div style={{ display: "flex", alignItems: "center", gap: "4px", padding: "4px 6px", flexShrink: 0, borderBottom: "1px solid rgba(0,0,0,0.5)", boxShadow: "var(--rule-hi)" }}>
        <Key tone="ghost" size={19} pad="0" title="Undo (Ctrl+Z)" disabled={cur === 0} onClick={() => jump(cur - 1)}>↶</Key>
        <Key tone="ghost" size={19} pad="0" title="Redo (Ctrl+⇧+Z)" disabled={cur === n} onClick={() => jump(cur + 1)}>↷</Key>
        <span style={{ ...mono, color: "var(--ink-caption)", marginLeft: "4px", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
          {cur} / {n}{n - cur ? " · " + (n - cur) + " to redo" : ""}
        </span>
        <span style={{ flex: 1 }}></span>
        {dirty ? <span title={savedAt == null ? "The saved state is no longer in history" : "Differs from the saved file"} style={{ display: "flex", alignItems: "center", gap: "5px", ...mono, color: "var(--ink-muted)" }}>
          <span style={{ width: "5px", height: "5px", borderRadius: "3px", background: "var(--accent-dirty)", boxShadow: "0 0 5px var(--accent-glow)" }}></span>unsaved
        </span> : null}
        {onClear ? <Key tone="ghost" size={19} pad="0" title="Clear history" disabled={!n} onClick={onClear}><Icon name="broom" size="var(--icon-key-sm)" /></Key> : null}
      </div>
      <div ref={box} tabIndex={0} role="listbox" aria-label="Undo history" aria-activedescendant={"uh-" + cur} onKeyDown={key} {...fp}
        onFocus={e => { setFocus(true); fp.onFocus && fp.onFocus(e); }} onBlur={e => { setFocus(false); fp.onBlur && fp.onBlur(e); }}
        style={{ flex: 1, minHeight: 0, overflowY: "auto", scrollbarWidth: "thin", outline: "none", ...ringStyle(ring), outlineOffset: "-2px" }}>
        {rows.map((r, i) => {
          const isCur = i === cur, ahead = i > cur, h = hov === i;
          const bg = isCur ? (focus ? "var(--accent)" : "rgba(255,255,255,0.1)") : h ? "var(--row-hover)" : i % 2 ? "var(--row-zebra)" : "transparent";
          const ink = isCur && focus ? "var(--ink-on-accent)" : isCur ? "var(--ink-max)" : ahead ? "var(--ink-disabled)" : i === 0 ? "var(--ink-body-2)" : "var(--ink-title)";
          const sub = isCur && focus ? "var(--ink-on-accent-2)" : ahead ? "var(--ink-disabled-glyph)" : "var(--ink-dim)";
          const tip = [r.t != null ? clock(r.t) + " · " + ago(r.t, T) : null, r.n > 1 ? r.n + " edits merged" : null, ahead ? "Click to redo to here" : i < cur ? "Click to undo to here" : null].filter(Boolean).join("\n");
          return (
            <div key={r.id} id={"uh-" + i} data-uh={i} role="option" aria-selected={isCur} title={tip || undefined}
              onMouseEnter={() => setHov(i)} onMouseLeave={() => setHov(null)} onMouseDown={() => jump(i)}
              style={{ position: "relative", display: "flex", alignItems: "center", gap: "7px", height: "21px", padding: "0 9px", cursor: "default", userSelect: "none",
                background: bg, boxShadow: isCur ? (focus ? "var(--row-select-inset)" : "inset 0 1px 0 rgba(255,255,255,0.08), inset 0 -1px 0 rgba(0,0,0,0.3)") : "none" }}>
              <span style={{ width: "12px", flex: "none", textAlign: "center", fontSize: "10px", color: isCur && focus ? "var(--ink-on-accent-2)" : ahead ? "var(--ink-disabled-glyph)" : "var(--ink-glyph)" }}>{renderGlyph(r.glyph || "·")}</span>
              <span style={{ flex: "none", maxWidth: "55%", fontSize: "var(--text-menu)", color: ink, fontStyle: i === 0 ? "italic" : "normal", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", textShadow: isCur && focus ? "none" : "var(--carve)" }}>{r.label}</span>
              <span style={{ flex: 1, minWidth: 0, ...mono, color: sub, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{[r.target, r.summary].filter(Boolean).join(" · ")}</span>
              {r.n > 1 ? <span style={{ flex: "none", padding: "0 5px", borderRadius: "var(--radius-pill)", background: isCur && focus ? "rgba(0,0,0,0.18)" : "rgba(0,0,0,0.45)", boxShadow: isCur && focus ? "none" : "var(--chip-inset-neutral)", ...mono, fontSize: "9px", color: isCur && focus ? "var(--ink-on-accent)" : ahead ? "var(--ink-disabled)" : "var(--ink-chip)" }}>×{r.n}</span> : null}
              {savedAt === i ? <span title="Saved here" style={{ flex: "none", fontFamily: "var(--font-mono)", fontSize: "8.5px", letterSpacing: "0.1em", textTransform: "uppercase", color: isCur && focus ? "var(--ink-on-accent-2)" : "var(--ink-caption)" }}>saved</span> : null}
              {isCur && cur < n ? <span style={{ position: "absolute", left: 0, right: 0, bottom: "-1px", height: "2px", background: "var(--accent)", boxShadow: "0 0 4px var(--accent-glow)", zIndex: 1, pointerEvents: "none" }}></span> : null}
            </div>
          );
        })}
      </div>
    </div>
  );
}
