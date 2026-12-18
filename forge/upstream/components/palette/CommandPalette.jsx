import React from "react";
import { Icon, renderGlyph } from "../keys/Icon.jsx";
import { Keycap } from "../keys/Keycap.jsx";

// Fuzzy match: contiguous substring beats scattered letters; word starts beat mid-word.
function match(c, q) {
  if (!q) return { score: 0, hits: [] };
  const L = c.label.toLowerCase(), Q = q.toLowerCase().trim();
  if (!Q) return { score: 0, hits: [] };
  const at = L.indexOf(Q);
  if (at >= 0) {
    const start = at === 0 || /[\s_\-./]/.test(L[at - 1]);
    return { score: 1000 + (start ? 200 : 0) - at * 2 - L.length * 0.1, hits: Array.from({ length: Q.length }, (_, i) => at + i) };
  }
  const hits = []; let j = 0, starts = 0;
  for (let i = 0; i < L.length && j < Q.length; i++) {
    if (L[i] === Q[j]) { hits.push(i); if (i === 0 || /[\s_\-./]/.test(L[i - 1])) starts++; j++; }
  }
  if (j === Q.length) return { score: 500 + starts * 30 - (hits[hits.length - 1] - hits[0]) * 4 - L.length * 0.1, hits };
  if (c.keywords && c.keywords.some(k => k.toLowerCase().includes(Q))) return { score: 100, hits: [] };
  return null;
}

function Label({ text, hits, active }) {
  if (!hits.length) return text;
  const set = new Set(hits);
  return Array.from(text).map((ch, i) => set.has(i)
    ? <span key={i} style={active ? { fontWeight: 600, textDecoration: "underline", textUnderlineOffset: "2px" } : { color: "var(--accent-match)", fontWeight: 500 }}>{ch}</span>
    : <React.Fragment key={i}>{ch}</React.Fragment>);
}

// Every action, one keystroke away. Opens centred near the top of the window; typing filters,
// ↑/↓ move (skipping disabled), ↵ runs, Esc clears the query, then closes. No dim, no animation.
// commands = [{ id, label, group?, glyph?, keys?: string[], hint?, keywords?: string[], disabled?, reason? }]
export function CommandPalette({ open = true, commands = [], recent = [], onRun, onClose, placeholder = "Type a command…", width = 460, inline = false }) {
  const [q, setQ] = React.useState("");
  const [active, setActive] = React.useState(null);
  const [hov, setHov] = React.useState(false);
  const input = React.useRef(null);
  const list = React.useRef(null);

  const sections = React.useMemo(() => {
    if (q.trim()) {
      const items = commands.map(c => ({ c, m: match(c, q) })).filter(x => x.m).sort((a, b) => b.m.score - a.m.score).map(x => ({ ...x.c, hits: x.m.hits }));
      return [{ title: null, items }];
    }
    const byId = Object.fromEntries(commands.map(c => [c.id, c]));
    const rec = recent.map(id => byId[id]).filter(Boolean);
    const out = rec.length ? [{ title: "recent", items: rec.map(c => ({ ...c, hits: [] })) }] : [];
    const groups = [];
    commands.forEach(c => { if (rec.includes(c)) return; const g = c.group || "commands"; let s = groups.find(x => x.title === g); if (!s) groups.push(s = { title: g, items: [] }); s.items.push({ ...c, hits: [] }); });
    return out.concat(groups);
  }, [q, commands, recent]);
  const flat = sections.flatMap(s => s.items);
  const enabled = flat.filter(c => !c.disabled);

  React.useEffect(() => { setActive(enabled[0] ? enabled[0].id : null); }, [q, open]);
  React.useEffect(() => { if (open) { setQ(""); input.current && input.current.focus(); } }, [open]);
  React.useEffect(() => {
    const box = list.current, el = box && box.querySelector('[data-cp-id="' + active + '"]');
    if (!el || hov) return;
    if (el.offsetTop < box.scrollTop) box.scrollTop = el.offsetTop - 22;
    else if (el.offsetTop + el.offsetHeight > box.scrollTop + box.clientHeight) box.scrollTop = el.offsetTop + el.offsetHeight - box.clientHeight + 4;
  }, [active]);

  if (!open) return null;
  const run = id => { const c = flat.find(x => x.id === id); if (!c || c.disabled) return; onRun && onRun(id); onClose && onClose(); };
  const step = d => { const i = enabled.findIndex(c => c.id === active); const n = enabled[Math.max(0, Math.min(enabled.length - 1, i + d))]; if (n) { setHov(false); setActive(n.id); } };
  const key = e => {
    if (e.key === "ArrowDown") { e.preventDefault(); step(1); }
    else if (e.key === "ArrowUp") { e.preventDefault(); step(-1); }
    else if (e.key === "PageDown") { e.preventDefault(); step(8); }
    else if (e.key === "PageUp") { e.preventDefault(); step(-8); }
    else if (e.key === "Enter") { e.preventDefault(); run(active); }
    else if (e.key === "Escape") { e.preventDefault(); if (q) setQ(""); else onClose && onClose(); }
  };
  const cur = flat.find(c => c.id === active);

  return (
    <div onMouseDown={() => onClose && onClose()} style={{ position: inline ? "absolute" : "fixed", inset: 0, zIndex: "var(--z-sheet)", display: "flex", flexDirection: "column", alignItems: "center", paddingTop: inline ? "36px" : "12vh", boxSizing: "border-box" }}>
      <div onMouseDown={e => e.stopPropagation()} role="dialog" aria-label="Command palette"
        style={{ width: width + "px", maxWidth: "calc(100% - 16px)", display: "flex", flexDirection: "column", overflow: "hidden", borderRadius: "var(--radius-panel)",
          background: "var(--surface-sheet)", backdropFilter: "var(--blur-sheet)", border: "1px solid var(--edge-sheet)", boxShadow: "var(--shadow-sheet)" }}>
        <div style={{ padding: "8px", borderBottom: "1px solid var(--rule)", boxShadow: "var(--rule-hi)" }}>
          <div style={{ display: "flex", alignItems: "center", gap: "8px", padding: "5px 10px", borderRadius: "var(--radius-search)", background: "var(--well-focus)", border: "1px solid var(--accent)", boxShadow: "var(--well-focus-ring)" }}>
            <span style={{ display: "flex", color: "var(--ink-muted)" }}><Icon name="magnifying-glass" size="var(--icon-key)" /></span>
            <input ref={input} value={q} placeholder={placeholder} onChange={e => setQ(e.target.value)} onKeyDown={key} spellCheck={false}
              role="combobox" aria-expanded="true" aria-activedescendant={active ? "cp-" + active : undefined}
              style={{ flex: 1, minWidth: 0, background: "transparent", border: "none", outline: "none", fontFamily: "var(--font-sans)", fontSize: "var(--text-body)", color: "var(--ink-value)" }} />
            <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-dim)" }}>{enabled.length}</span>
          </div>
        </div>
        <div ref={list} role="listbox" style={{ position: "relative", maxHeight: "308px", overflowY: "auto", scrollbarWidth: "thin", padding: "var(--pad-sheet)" }}>
          {flat.length === 0 ? (
            <div style={{ padding: "22px 12px", display: "flex", flexDirection: "column", alignItems: "center", gap: "6px" }}>
              <span style={{ display: "flex", color: "var(--ink-empty)" }}><Icon name="magnifying-glass" size="var(--icon-empty)" /></span>
              <span style={{ fontSize: "11px", color: "var(--ink-dim)" }}>No commands match “{q.trim()}”</span>
            </div>
          ) : sections.map((s, si) => (
            <div key={s.title || si}>
              {s.title ? <div style={{ padding: si ? "9px 8px 3px" : "5px 8px 3px", fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-label)" }}>{s.title}</div> : null}
              {s.items.map(c => {
                const off = !!c.disabled, a = c.id === active && !off;
                return (
                  <div key={c.id} id={"cp-" + c.id} data-cp-id={c.id} role="option" aria-selected={a} aria-disabled={off || undefined} title={off && c.reason ? c.reason : undefined}
                    onMouseMove={() => { if (!off && active !== c.id) { setHov(true); setActive(c.id); } }} onClick={() => run(c.id)}
                    style={{ display: "flex", alignItems: "center", gap: "8px", height: "var(--h-menu-row)", padding: "0 8px", borderRadius: "var(--radius)", cursor: "default", userSelect: "none",
                      background: a ? "var(--accent)" : "transparent", boxShadow: a ? "var(--row-hover-inset)" : "none" }}>
                    <span style={{ width: "12px", flex: "none", textAlign: "center", fontSize: "10.5px", color: off ? "var(--ink-disabled-glyph)" : a ? "var(--ink-on-accent-2)" : "var(--ink-muted)" }}>{renderGlyph(c.glyph || "")}</span>
                    <span style={{ flex: 1, minWidth: 0, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", fontSize: "var(--text-menu)", color: off ? "var(--ink-disabled)" : a ? "var(--ink-on-accent)" : "var(--ink-menu)", textShadow: a ? "none" : "var(--carve)" }}>
                      <Label text={c.label} hits={off ? [] : c.hits} active={a} />
                    </span>
                    {q.trim() && c.group ? <span style={{ flex: "none", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: off ? "var(--ink-disabled-key)" : a ? "var(--ink-on-accent-2)" : "var(--ink-dim)" }}>{c.group}</span> : null}
                    {c.keys ? <span style={{ flex: "none", minWidth: "44px", textAlign: "right" }}><Keycap variant="flat" keys={c.keys} context={off ? "disabled" : a ? "accent" : "idle"} /></span> : null}
                  </div>
                );
              })}
            </div>
          ))}
        </div>
        <div style={{ display: "flex", alignItems: "center", gap: "12px", padding: "5px 10px", background: "var(--surface-status-opaque)", borderTop: "1px solid var(--rule)", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-muted)" }}>
          <span style={{ flex: 1, minWidth: 0, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", fontFamily: "var(--font-sans)", fontSize: "var(--text-row)", color: "var(--ink-body-2)" }}>{cur && cur.hint ? cur.hint : ""}</span>
          <span style={{ display: "flex", gap: "5px", alignItems: "center" }}><Keycap keys={["↑", "↓"]} />move</span>
          <span style={{ display: "flex", gap: "5px", alignItems: "center" }}><Keycap keys={["↵"]} />run</span>
          <span style={{ display: "flex", gap: "5px", alignItems: "center" }}><Keycap keys={["esc"]} />{q ? "clear" : "close"}</span>
        </div>
      </div>
    </div>
  );
}
