import React from "react";
import { tokenize, synColor } from "./syntax.js";

// Read-only highlighted code, numbered down the left. Geometry from agent-ui's tool-output
// listing (transcript_cards.rs Row::Listing): 12px side pad, 30px right-aligned number column,
// 10px gap, numbers in --code-number. Marked lines wash the whole row, gutter included.
export const GUT = 52;
export const MARKS = {
  error: { row: "var(--log-error-row)", ink: "var(--danger-text)", label: "Error" },
  warning: { row: "var(--log-warn-row)", ink: "var(--warn-meta)", label: "Warning" },
  info: { row: null, ink: "var(--syn-function)", label: "Info" },
  added: { row: "var(--code-added-row)", ink: "var(--ok-chip-ink)" },
  removed: { row: "var(--code-removed-row)", ink: "var(--danger-soft-ink)" },
};
const SIZES = { dense: { font: "var(--text-dense)", lh: 13 }, body: { font: "var(--text-body)", lh: 18 } };

export const codeGutter = (wash, color) => ({ position: "sticky", left: 0, zIndex: 2, flex: "none", width: GUT + "px", boxSizing: "border-box", paddingRight: "10px", textAlign: "right",
  color, background: wash ? `linear-gradient(${wash}, ${wash}), var(--code-bg)` : "var(--code-bg)", userSelect: "none", fontVariantNumeric: "tabular-nums" });

const squiggle = sev => ({ textDecorationLine: "underline", textDecorationStyle: "wavy", textDecorationColor: (MARKS[sev] || MARKS.error).ink, textDecorationSkipInk: "none", textUnderlineOffset: "3px", textDecorationThickness: "1px" });

// tokens of one line → spans; ds = [{a, b, severity}] column ranges get a wavy underline.
export function paintTokens(toks, ds = []) {
  if (!ds.length) return toks.map(([t, c], k) => <span key={k} style={{ color: synColor(c) }}>{t}</span>);
  const out = []; let o = 0;
  toks.forEach(([t, c], k) => {
    const cuts = new Set([0, t.length]);
    ds.forEach(d => [d.a - o, d.b - o].forEach(x => { if (x > 0 && x < t.length) cuts.add(x); }));
    const cs = [...cuts].sort((x, y) => x - y);
    for (let j = 0; j < cs.length - 1; j++) {
      const s = o + cs[j], e = o + cs[j + 1], d = ds.find(d => s >= d.a && e <= d.b);
      out.push(<span key={k + "-" + j} style={{ color: synColor(c), ...(d ? squiggle(d.severity) : null) }}>{t.slice(cs[j], cs[j + 1])}</span>);
    }
    o += t.length;
  });
  return out;
}

export function CodeView({ code = "", language = "plain", start = 1, numbers = true, wrap = false, marks = {}, current, size = "dense", height, maxHeight, style }) {
  const z = SIZES[size] || SIZES.dense;
  const lines = React.useMemo(() => tokenize(code.replace(/\n$/, ""), language), [code, language]);
  const px = v => typeof v === "number" ? v + "px" : v;
  return (
    <div style={{ background: "var(--code-bg)", border: "1px solid var(--well-border)", borderRadius: "var(--radius)", boxShadow: "var(--well-inset-row)", overflow: "auto", scrollbarWidth: "thin",
      height: px(height), maxHeight: px(maxHeight), fontFamily: "var(--font-mono)", fontSize: z.font, lineHeight: z.lh + "px", ...style }}>
      <div style={{ width: wrap ? "auto" : "max-content", minWidth: "100%", padding: "6px 0", boxSizing: "border-box" }}>
        {lines.map((toks, i) => {
          const n = start + i, m = MARKS[marks[n]], wash = m ? m.row : current === n ? "var(--code-line-current)" : null;
          return (
            <div key={i} style={{ display: "flex", minHeight: z.lh + "px", background: wash || "transparent" }}>
              {numbers ? <span style={{ ...codeGutter(wash, m ? m.ink : current === n ? "var(--code-number-current)" : "var(--code-number)"), position: wrap ? "relative" : "sticky" }}>{n}</span> : <span style={{ width: "12px", flex: "none" }}></span>}
              <span style={{ flex: wrap ? 1 : "none", minWidth: 0, whiteSpace: wrap ? "pre-wrap" : "pre", overflowWrap: "anywhere", paddingRight: "12px", userSelect: "text" }}>{paintTokens(toks)}</span>
            </div>
          );
        })}
      </div>
    </div>
  );
}
