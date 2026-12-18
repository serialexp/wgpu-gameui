import React from "react";
import { tokenize, KEYWORDS, identifiers, LANG_LABEL } from "./syntax.js";
import { paintTokens, codeGutter, MARKS, GUT } from "./CodeView.jsx";
import { Icon } from "../keys/Icon.jsx";

// Source editor: CodeView's gutter and inks at body size (12/18), with a transparent textarea laid
// exactly over the highlighted text, as wgpu-gameui's text_area_syntax draws one buffer twice.
// Keys: Tab / Shift-Tab indent (lines too), Enter keeps indent and opens blocks, brackets and
// quotes auto-close, Backspace eats a pair or an indent step, Ctrl-Space completes.
const LH = 18, PADY = 6, PADX = 12;
const OPEN = { "(": ")", "[": "]", "{": "}", '"': '"', "'": "'", "`": "`" };
const KIND = { function: ["fn", "--syn-function"], keyword: ["kw", "--syn-keyword"], type: ["ty", "--syn-type"], field: ["fd", "--syn-symbol"], constant: ["k", "--syn-literal"], variable: ["v", "--syn-variable"] };

function norm(diags, raw) {
  return diags.map(d => {
    const line = raw[d.line - 1] || "", a = Math.max(0, (d.col || 1) - 1);
    let b = d.end ? d.end - 1 : a + ((/^\w+/.exec(line.slice(a)) || ["x"])[0].length);
    return { severity: "error", ...d, a, b: Math.max(b, a + 1) };
  });
}

export function CodeEditor({ value, defaultValue = "", onChange, language = "plain", diagnostics = [], completions = [], tabSize = 4, readOnly = false, placeholder, height = 260, status = true, autoClose = true, style }) {
  const [own, setOwn] = React.useState(defaultValue);
  const v = value != null ? value : own;
  const ta = React.useRef(null), box = React.useRef(null), probe = React.useRef(null), busy = React.useRef(false);
  const [cw, setCw] = React.useState(7.2);
  const [car, setCar] = React.useState({ line: 0, col: 0, sel: 0 });
  const [focus, setFocus] = React.useState(false);
  const [ac, setAc] = React.useState(null);
  const [tip, setTip] = React.useState(null);
  const unit = " ".repeat(tabSize);
  const raw = React.useMemo(() => v.split("\n"), [v]);
  const lines = React.useMemo(() => tokenize(v, language), [v, language]);
  const diags = React.useMemo(() => norm(diagnostics, raw), [diagnostics, raw]);
  const byLine = React.useMemo(() => { const m = {}; diags.forEach(d => (m[d.line] = m[d.line] || []).push(d)); return m; }, [diags]);
  React.useEffect(() => {
    const measure = () => { if (probe.current) setCw(probe.current.getBoundingClientRect().width / 40); };
    measure(); document.fonts && document.fonts.ready.then(measure);
  }, []);

  const sync = () => { const t = ta.current; if (!t) return; const p = t.selectionStart, before = t.value.slice(0, p); setCar({ line: before.split("\n").length - 1, col: p - before.lastIndexOf("\n") - 1, sel: t.selectionEnd - p }); };
  const commit = s => { if (value == null) setOwn(s); onChange && onChange(s); };
  const put = (text, s, e) => {
    const t = ta.current; busy.current = true; t.focus();
    if (s != null) t.setSelectionRange(s, e != null ? e : s);
    const ok = text === "" ? (t.selectionStart === t.selectionEnd || document.execCommand("delete")) : document.execCommand("insertText", false, text);
    if (!ok) { t.setRangeText(text, t.selectionStart, t.selectionEnd, "end"); commit(t.value); }
    busy.current = false;
  };
  const caretTo = p => { ta.current.setSelectionRange(p, p); sync(); };

  const suggest = force => {
    const t = ta.current, p = t.selectionStart;
    if (t.selectionEnd !== p) return setAc(null);
    const pre = ((/[A-Za-z_]\w*$/.exec(t.value.slice(0, p)) || [""])[0]);
    if (!pre && !force) return setAc(null);
    const seen = new Set(), pool = [], add = o => { if (!seen.has(o.label)) { seen.add(o.label); pool.push(o); } };
    completions.forEach(c => add(typeof c === "string" ? { label: c, kind: "variable" } : c));
    (KEYWORDS[language] || []).forEach(k => add({ label: k, kind: "keyword" }));
    identifiers(t.value, language).forEach(k => add({ label: k, kind: "variable" }));
    const lo = pre.toLowerCase(), items = pool.filter(o => o.label.toLowerCase().startsWith(lo) && o.label !== pre).slice(0, 8);
    setAc(items.length ? { from: p - pre.length, pre, items, i: 0 } : null);
  };
  const accept = o => {
    const t = ta.current, end = t.selectionStart, call = o.kind === "function" && t.value[end] !== "(";
    put(o.label + (call ? "()" : ""), ac.from, end);
    if (call) caretTo(ta.current.selectionStart - 1);
    setAc(null);
  };

  const change = e => {
    commit(e.target.value);
    if (busy.current) return;
    const it = e.nativeEvent.inputType || "", data = e.nativeEvent.data || "";
    if ((it === "insertText" && /^\w+$/.test(data)) || (ac && it.startsWith("delete"))) setTimeout(() => suggest(), 0); else setAc(null);
  };

  const key = e => {
    const t = ta.current, s = t.selectionStart, en = t.selectionEnd, val = t.value, prev = val[s - 1], next = val[s];
    if (ac) {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); const d = e.key === "ArrowDown" ? 1 : -1; setAc({ ...ac, i: (ac.i + d + ac.items.length) % ac.items.length }); return; }
      if (e.key === "Enter" || e.key === "Tab") { e.preventDefault(); accept(ac.items[ac.i]); return; }
      if (e.key === "Escape") { e.preventDefault(); setAc(null); return; }
    }
    if (readOnly) return;
    if (e.key === " " && (e.ctrlKey || e.metaKey)) { e.preventDefault(); suggest(true); return; }
    const ls = val.lastIndexOf("\n", s - 1) + 1;
    if (e.key === "Tab") {
      e.preventDefault();
      const multi = val.slice(s, en).includes("\n");
      if (multi || e.shiftKey) {
        let le = val.indexOf("\n", en > s && val[en - 1] === "\n" ? en - 1 : en); if (le < 0) le = val.length;
        const blk = val.slice(ls, le).split("\n").map(l => e.shiftKey ? l.replace(new RegExp("^ {1," + tabSize + "}"), "") : unit + l).join("\n");
        put(blk, ls, le);
        if (multi) t.setSelectionRange(ls, ls + blk.length); else caretTo(Math.max(ls, s + blk.length - (le - ls)));
      } else put(" ".repeat(tabSize - (s - ls) % tabSize));
      return;
    }
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      const head = val.slice(ls, s), ind = /^[ \t]*/.exec(head)[0], h = head.trimEnd();
      const opens = /[{([]$/.test(h) || (language === "lua" && (/\b(then|do|else|repeat)$/.test(h) || /\bfunction\b[^)]*\)$/.test(h)));
      if (opens && next && ")]}".includes(next) && en === s) { put("\n" + ind + unit + "\n" + ind); caretTo(s + 1 + ind.length + unit.length); }
      else put("\n" + ind + (opens ? unit : ""));
      return;
    }
    if (autoClose && !e.ctrlKey && !e.metaKey && !e.altKey) {
      if (OPEN[e.key] && en > s) { e.preventDefault(); const sel = val.slice(s, en); put(e.key + sel + OPEN[e.key]); t.setSelectionRange(s + 1, s + 1 + sel.length); return; }
      if (e.key.length === 1 && ")]}\"'`".includes(e.key) && next === e.key && en === s) { e.preventDefault(); caretTo(s + 1); return; }
      if (OPEN[e.key] && en === s) {
        const quote = OPEN[e.key] === e.key;
        if (!(quote && (/\w/.test(prev || "") || /\w/.test(next || "") || (e.key === "'" && language === "rust")))) { e.preventDefault(); put(e.key + OPEN[e.key]); caretTo(s + 1); return; }
      }
      if (e.key === "Backspace" && en === s && prev && OPEN[prev] === next) { e.preventDefault(); put("", s - 1, s + 1); return; }
    }
    if (e.key === "Backspace" && en === s && s > ls && /^ +$/.test(val.slice(ls, s))) { e.preventDefault(); put("", s - ((s - ls) % tabSize || tabSize), s); }
  };

  const hover = e => {
    const r = ta.current.getBoundingClientRect(), ln = Math.floor((e.clientY - r.top - PADY) / LH) + 1, col = Math.floor((e.clientX - r.left) / cw);
    const d = (byLine[ln] || []).find(d => col >= d.a && col < d.b);
    setTip(t => d ? (t && t.d === d ? t : { d, line: ln }) : (t && t.gutter ? t : null));
  };
  const jump = sev => {
    const list = diags.filter(d => d.severity === sev).sort((x, y) => x.line - y.line || x.a - y.a); if (!list.length) return;
    const d = list.find(d => d.line - 1 > car.line || (d.line - 1 === car.line && d.a > car.col)) || list[0];
    let p = 0; for (let i = 0; i < d.line - 1; i++) p += raw[i].length + 1;
    ta.current.focus(); caretTo(p + d.a);
    const b = box.current; b.scrollTop = Math.max(0, PADY + (d.line - 1) * LH - b.clientHeight / 2);
  };

  const view = box.current ? box.current.scrollTop + box.current.clientHeight : Infinity;
  const below = (line, h) => { const top = PADY + line * LH + 2; return top + h > view ? { top: PADY + (line - 1) * LH - 2 + "px", transform: "translateY(-100%)" } : { top: top + "px" }; };
  const showCur = focus && car.sel === 0;
  const nErr = diags.filter(d => d.severity === "error").length, nWarn = diags.filter(d => d.severity === "warning").length;
  const acCol = ac ? ac.from - (v.lastIndexOf("\n", ac.from - 1) + 1) : 0;
  const tipSv = tip && (MARKS[tip.d.severity] || MARKS.error);
  const stat = { display: "flex", alignItems: "center", gap: "4px", background: "none", border: "none", padding: 0, font: "inherit", cursor: "default" };

  return (
    <div style={{ display: "flex", flexDirection: "column", height: typeof height === "number" ? height + "px" : height, background: "var(--code-bg)", border: "1px solid " + (focus ? "var(--accent)" : "var(--well-border)"),
      borderRadius: "var(--radius)", boxShadow: focus ? "var(--well-focus-ring)" : "var(--well-inset-row)", overflow: "hidden", fontFamily: "var(--font-mono)", ...style }}>
      <div ref={box} onScroll={() => setTip(null)} style={{ flex: 1, minHeight: 0, overflow: "auto", position: "relative", scrollbarWidth: "thin" }}>
        <div style={{ position: "relative", width: "max-content", minWidth: "100%", minHeight: "100%", padding: PADY + "px 0", boxSizing: "border-box", fontSize: "var(--text-body)", lineHeight: LH + "px", tabSize }}>
          {lines.map((toks, i) => {
            const n = i + 1, ds = byLine[n] || [], worst = ds.find(d => d.severity === "error") || ds[0], sv = worst && (MARKS[worst.severity] || MARKS.error), cur = showCur && i === car.line;
            const wash = sv && sv.row ? sv.row : cur ? "var(--code-line-current)" : null;
            return (
              <div key={i} style={{ display: "flex", height: LH + "px", background: wash || "transparent" }}>
                <span onMouseEnter={worst ? () => setTip({ d: worst, line: n, gutter: true }) : undefined} onMouseLeave={worst ? () => setTip(null) : undefined}
                  style={codeGutter(wash, sv ? sv.ink : cur ? "var(--code-number-current)" : "var(--code-number)")}>
                  {sv ? <span style={{ position: "absolute", left: "5px", top: "50%", width: "5px", height: "5px", marginTop: "-2.5px", borderRadius: "50%", background: sv.ink, boxShadow: "0 0 4px " + sv.ink }}></span> : null}{n}
                </span>
                <span style={{ whiteSpace: "pre", paddingRight: PADX + "px" }}>{i === 0 && !v && placeholder ? <span style={{ color: "var(--ink-dim)" }}>{placeholder}</span> : paintTokens(toks, ds)}</span>
              </div>
            );
          })}
          <textarea ref={ta} className="forge-code-input" value={v} readOnly={readOnly} spellCheck={false} autoCapitalize="off" autoComplete="off" autoCorrect="off" wrap="off" aria-label={(LANG_LABEL[language] || "Code") + " editor"}
            onChange={change} onKeyDown={key} onKeyUp={e => { sync(); if (/^(ArrowLeft|ArrowRight|Home|End|PageUp|PageDown)$/.test(e.key)) setAc(null); }} onMouseDown={() => setAc(null)} onSelect={sync}
            onFocus={() => { setFocus(true); sync(); }} onBlur={() => { setFocus(false); setAc(null); }} onMouseMove={hover} onMouseLeave={() => setTip(t => t && t.gutter ? t : null)}
            style={{ position: "absolute", zIndex: 1, top: 0, left: GUT + "px", width: `calc(100% - ${GUT}px)`, height: "100%", margin: 0, padding: `${PADY}px ${PADX}px ${PADY}px 0`, boxSizing: "border-box", border: "none", outline: "none", resize: "none",
              overflow: "hidden", background: "transparent", color: "transparent", caretColor: "var(--code-caret)", font: "inherit", lineHeight: LH + "px", whiteSpace: "pre", tabSize }}></textarea>
          {ac && focus ? (
            <div onMouseDown={e => e.preventDefault()} style={{ position: "absolute", zIndex: 5, left: Math.max(4, GUT + acCol * cw - 31) + "px", ...below(car.line + 1, ac.items.length * 20 + 8), minWidth: "220px", padding: "3px",
              background: "var(--surface-dropdown)", border: "1px solid var(--edge-sheet)", borderRadius: "var(--radius)", boxShadow: "var(--shadow-dropdown)", fontSize: "var(--text-dense)", lineHeight: "20px" }}>
              {ac.items.map((o, k) => {
                const on = k === ac.i, [tag, col] = KIND[o.kind] || KIND.variable;
                return (
                  <div key={o.label} onMouseEnter={() => setAc({ ...ac, i: k })} onClick={() => accept(o)} style={{ display: "flex", alignItems: "center", gap: "6px", height: "20px", padding: "0 6px", borderRadius: "2px", cursor: "default",
                    background: on ? "var(--accent)" : "transparent", color: on ? "var(--ink-on-accent)" : "var(--ink-menu)" }}>
                    <span style={{ width: "18px", flex: "none", textAlign: "center", fontSize: "var(--text-caption)", color: on ? "var(--ink-on-accent-2)" : `var(${col})` }}>{tag}</span>
                    <span style={{ flex: 1, whiteSpace: "pre" }}><span style={{ fontWeight: 600, color: on ? "inherit" : "var(--ink-max)" }}>{o.label.slice(0, ac.pre.length)}</span>{o.label.slice(ac.pre.length)}</span>
                    {o.detail ? <span style={{ fontSize: "var(--text-meta)", color: on ? "var(--ink-on-accent-2)" : "var(--ink-caption)" }}>{o.detail}</span> : null}
                  </div>
                );
              })}
            </div>
          ) : null}
          {tip ? (
            <div style={{ position: "absolute", zIndex: 6, left: (tip.gutter ? 4 : GUT + tip.d.a * cw) + "px", ...below(tip.line, 40), width: "max-content", maxWidth: "380px", padding: "5px 8px", pointerEvents: "none",
              background: "var(--surface-tooltip)", border: "1px solid var(--edge-sheet)", borderRadius: "var(--radius)", boxShadow: "var(--shadow-tooltip)", fontFamily: "var(--font-sans)", fontSize: "var(--text-row)", lineHeight: 1.45, color: "var(--ink-value)", whiteSpace: "normal" }}>
              <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-badge)", textTransform: "uppercase", color: tipSv.ink, marginRight: "7px" }}>{tipSv.label}{tip.d.code ? " " + tip.d.code : ""}</span>{tip.d.message}
            </div>
          ) : null}
        </div>
        <span ref={probe} aria-hidden="true" style={{ position: "absolute", visibility: "hidden", whiteSpace: "pre", fontSize: "var(--text-body)", top: 0, left: 0 }}>{"0".repeat(40)}</span>
      </div>
      {status ? (
        <div style={{ display: "flex", alignItems: "center", gap: "12px", height: "20px", flex: "none", padding: "0 9px", borderTop: "1px solid var(--edge-hard)", background: "var(--surface-status-opaque)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.05)",
          fontSize: "var(--text-meta)", color: "var(--ink-muted)", userSelect: "none" }}>
          <button onClick={() => jump("error")} title="Next error" style={{ ...stat, color: nErr ? "var(--danger-text)" : "var(--ink-muted)" }}><Icon name="x-circle" size={12} />{nErr}</button>
          <button onClick={() => jump("warning")} title="Next warning" style={{ ...stat, color: nWarn ? "var(--warn-meta)" : "var(--ink-muted)" }}><Icon name="warning" size={12} />{nWarn}</button>
          <span style={{ flex: 1 }}></span>
          <span>Ln {car.line + 1}, Col {car.col + 1}{car.sel ? " (" + car.sel + " selected)" : ""}</span>
          <span>Spaces: {tabSize}</span>
          <span style={{ color: "var(--ink-2)" }}>{LANG_LABEL[language] || language}</span>
        </div>
      ) : null}
    </div>
  );
}
