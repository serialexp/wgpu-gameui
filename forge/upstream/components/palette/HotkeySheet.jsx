import React from "react";
import { Keycap } from "../keys/Keycap.jsx";
import { Key } from "../keys/Key.jsx";

const MODS = { Ctrl: "Ctrl", Control: "Ctrl", Shift: "Shift", "⇧": "Shift", Alt: "Alt", Option: "Alt", "⌥": "Alt", Cmd: "Cmd", Meta: "Cmd", "⌘": "Cmd" };
const EV_MOD = { Control: "Ctrl", Shift: "Shift", Alt: "Alt", Meta: "Cmd" };
const sig = keys => { const k = (keys || []).map(x => MODS[x] || String(x).toUpperCase()); return k.filter(x => MODS[x]).sort().concat(k.filter(x => !MODS[x])).join("+"); };
const modsOf = keys => new Set((keys || []).map(x => MODS[x]).filter(Boolean));

function Hit({ text, q }) {
  const i = q ? text.toLowerCase().indexOf(q) : -1;
  if (i < 0) return text;
  return <>{text.slice(0, i)}<span style={{ color: "var(--accent-match)", fontWeight: 500 }}>{text.slice(i, i + q.length)}</span>{text.slice(i + q.length)}</>;
}

// Every shortcut on one sheet, grouped. Type to filter by name or key ("ctrl s"); hold a modifier to
// see only what it unlocks. Changed bindings get the settings dot; clashes get a warn mark.
// groups = [{ title, scope?, items: [{ id?, label, keys, changed?, hint? }] }]
export function HotkeySheet({ open = true, groups = [], onClose, onEdit, title = "Keyboard Shortcuts", width = 720, inline = false }) {
  const [q, setQ] = React.useState("");
  const [held, setHeld] = React.useState([]);
  const input = React.useRef(null);

  React.useEffect(() => { if (open) { setQ(""); setHeld([]); input.current && input.current.focus(); } }, [open]);
  React.useEffect(() => {
    if (!open) return;
    const sync = e => setHeld(["Ctrl", "Shift", "Alt", "Cmd"].filter(m => m === "Ctrl" ? e.ctrlKey : m === "Shift" ? e.shiftKey : m === "Alt" ? e.altKey : e.metaKey));
    const down = e => { if (EV_MOD[e.key]) sync(e); };
    const up = e => { if (EV_MOD[e.key]) sync(e); };
    const clear = () => setHeld([]);
    window.addEventListener("keydown", down); window.addEventListener("keyup", up); window.addEventListener("blur", clear);
    return () => { window.removeEventListener("keydown", down); window.removeEventListener("keyup", up); window.removeEventListener("blur", clear); };
  }, [open]);

  const clashes = React.useMemo(() => {
    const by = {};
    groups.forEach(g => g.items.forEach(it => { if (!it.keys || !it.keys.length) return; const s = sig(it.keys); (by[s] = by[s] || []).push(it.label); }));
    return by;
  }, [groups]);

  if (!open) return null;
  const Q = q.trim().toLowerCase();
  const keyText = it => (it.keys || []).map(k => (MODS[k] || k).toLowerCase()).join(" ");
  const shown = groups.map(g => ({ ...g, items: g.items.filter(it => !Q || it.label.toLowerCase().includes(Q) || keyText(it).includes(Q) || keyText(it).replace(/ /g, "+").includes(Q) || (g.title || "").toLowerCase().includes(Q)) })).filter(g => g.items.length);
  const total = groups.reduce((a, g) => a + g.items.length, 0), count = shown.reduce((a, g) => a + g.items.length, 0);
  const nClash = Object.values(clashes).filter(v => v.length > 1).length;
  const lit = it => { if (!held.length) return true; const m = modsOf(it.keys); return held.every(h => m.has(h)) && m.size === held.length; };
  const key = e => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); if (q) setQ(""); else onClose && onClose(); } };
  const mono = { fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)" };

  return (
    <div onMouseDown={() => onClose && onClose()} style={{ position: inline ? "absolute" : "fixed", inset: 0, zIndex: "var(--z-sheet)", display: "flex", flexDirection: "column", alignItems: "center", padding: inline ? "28px 8px" : "8vh 8px", boxSizing: "border-box" }}>
      <div onMouseDown={e => e.stopPropagation()} onKeyDown={key} role="dialog" aria-label={title}
        style={{ width: width + "px", maxWidth: "100%", maxHeight: "100%", display: "flex", flexDirection: "column", overflow: "hidden", borderRadius: "var(--radius-panel)",
          background: "var(--surface-sheet)", backdropFilter: "var(--blur-sheet)", border: "1px solid var(--edge-sheet)", boxShadow: "var(--shadow-sheet)" }}>
        <div style={{ display: "flex", alignItems: "center", gap: "10px", padding: "8px 8px 8px 12px", borderBottom: "1px solid var(--rule)", boxShadow: "var(--rule-hi)" }}>
          <span style={{ flex: "none", fontSize: "var(--text-menu)", fontWeight: 600, color: "var(--ink-emph)", textShadow: "var(--carve)" }}>{title}</span>
          <div style={{ flex: 1, minWidth: 0, display: "flex", alignItems: "center", gap: "8px", padding: "4px 10px", borderRadius: "var(--radius-search)", background: "var(--well-focus)", border: "1px solid var(--accent)", boxShadow: "var(--well-focus-ring)" }}>
            <span style={{ fontSize: "12px", color: "var(--ink-muted)" }}>⌕</span>
            <input ref={input} value={q} placeholder="Filter by name or key — e.g. ctrl s" onChange={e => setQ(e.target.value)} spellCheck={false}
              style={{ flex: 1, minWidth: 0, background: "transparent", border: "none", outline: "none", fontFamily: "var(--font-sans)", fontSize: "var(--text-body)", color: "var(--ink-value)" }} />
            <span style={{ ...mono, color: "var(--ink-dim)" }}>{Q ? count + " / " + total : total}</span>
          </div>
          {onClose ? <Key tone="ghost" size={20} pad="0" fontSize={11} title="Close" onClick={onClose}>×</Key> : null}
        </div>
        <div style={{ position: "relative", flex: 1, minHeight: 0, overflowY: "auto", scrollbarWidth: "thin", padding: "6px 12px 12px" }}>
          {held.length ? <div style={{ position: "sticky", top: 0, zIndex: 1, display: "flex", justifyContent: "center", padding: "2px 0 6px" }}>
            <span style={{ display: "flex", alignItems: "center", gap: "6px", padding: "3px 8px", borderRadius: "var(--radius)", background: "var(--surface-status-opaque)", border: "1px solid var(--rule)", ...mono, color: "var(--ink-muted)" }}>
              holding <Keycap keys={held} context="idle" />
            </span>
          </div> : null}
          {shown.length === 0 ? (
            <div style={{ padding: "28px 12px", display: "flex", flexDirection: "column", alignItems: "center", gap: "6px" }}>
              <span style={{ fontSize: "20px", color: "var(--ink-empty)" }}>⌨</span>
              <span style={{ fontSize: "11px", color: "var(--ink-dim)" }}>No shortcuts match “{q.trim()}”</span>
            </div>
          ) : (
            <div style={{ columnWidth: "208px", columnGap: "20px" }}>
              {shown.map((g, gi) => (
                <div key={(g.scope || "") + g.title + gi} style={{ breakInside: "avoid", paddingTop: "8px" }}>
                  <div style={{ display: "flex", alignItems: "baseline", gap: "6px", padding: "0 2px 4px", borderBottom: "1px solid var(--rule)", marginBottom: "3px" }}>
                    <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-label)" }}>{g.title}</span>
                    {g.scope ? <span style={{ marginLeft: "auto", ...mono, color: "var(--ink-dim)" }}>{g.scope}</span> : null}
                  </div>
                  {g.items.map((it, ii) => {
                    const on = lit(it), clash = it.keys && it.keys.length && (clashes[sig(it.keys)] || []).length > 1;
                    const others = clash ? clashes[sig(it.keys)].filter(l => l !== it.label) : [];
                    return (
                      <div key={it.id || it.label + ii} title={[it.hint, clash ? "Also bound to: " + others.join(", ") : null].filter(Boolean).join("\n") || undefined}
                        onClick={onEdit ? () => onEdit(it.id || it.label) : undefined}
                        style={{ display: "flex", alignItems: "center", gap: "6px", minHeight: "var(--h-menu-row)", padding: "1px 2px", borderRadius: "var(--radius)", cursor: onEdit ? "pointer" : "default",
                          opacity: on ? 1 : 0.3, transition: "opacity 80ms" }}
                        onMouseEnter={onEdit ? e => { e.currentTarget.style.background = "var(--row-hover, rgba(255,255,255,0.05))"; } : undefined}
                        onMouseLeave={onEdit ? e => { e.currentTarget.style.background = "transparent"; } : undefined}>
                        <span style={{ flex: "none", width: "5px", display: "flex", justifyContent: "center" }}>
                          {it.changed ? <span title="Changed from default" style={{ width: "5px", height: "5px", borderRadius: "3px", background: "var(--accent-dirty)", boxShadow: "0 0 5px var(--accent-glow)" }}></span> : null}
                        </span>
                        <span style={{ flex: 1, minWidth: 0, fontSize: "var(--text-row)", color: it.changed ? "var(--ink-emph)" : "var(--ink-menu)", textShadow: "var(--carve)", textWrap: "pretty" }}><Hit text={it.label} q={Q} /></span>
                        {clash ? <span style={{ flex: "none", ...mono, fontWeight: 600, color: "var(--warn-meta)" }}>!</span> : null}
                        <span style={{ flex: "none", minWidth: "44px", textAlign: "right" }}>{it.keys && it.keys.length ? <Keycap variant="flat" keys={it.keys} /> : <span style={{ ...mono, color: "var(--ink-dim)" }}>unbound</span>}</span>
                      </div>
                    );
                  })}
                </div>
              ))}
            </div>
          )}
        </div>
        <div style={{ display: "flex", alignItems: "center", gap: "12px", padding: "5px 10px", background: "var(--surface-status-opaque)", borderTop: "1px solid var(--rule)", ...mono, color: "var(--ink-muted)" }}>
          {nClash ? <span style={{ color: "var(--warn-meta)" }}>! {nClash} {nClash === 1 ? "clash" : "clashes"}</span> : null}
          <span style={{ display: "flex", gap: "5px", alignItems: "center" }}><Keycap keys={["Ctrl"]} /><Keycap keys={["⇧"]} /><Keycap keys={["Alt"]} />hold to filter</span>
          <span style={{ display: "flex", gap: "5px", alignItems: "center" }}><Keycap keys={["esc"]} />{q ? "clear" : "close"}</span>
          {onEdit ? <span style={{ marginLeft: "auto" }}><Key tone="ghost" pad="2px 8px" fontSize={10.5} onClick={() => onEdit(null)}>Edit Keymap…</Key></span> : null}
        </div>
      </div>
    </div>
  );
}

// Build groups from a SettingsPanel schema: one group per section of keybind settings, scoped by page.
HotkeySheet.fromSchema = (schema, values = {}) => {
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const out = [];
  (schema || []).forEach(tab => (tab.pages || []).forEach(page => (page.sections || []).forEach(sec => {
    const items = (sec.settings || []).filter(s => s.type === "keybind").map(s => {
      const v = values[s.key] === undefined ? s.default : values[s.key];
      return { id: s.key, label: s.label, keys: v, changed: !same(v, s.default), hint: s.description };
    });
    if (items.length) out.push({ title: sec.title || page.label, scope: page.label, items });
  })));
  return out;
};
