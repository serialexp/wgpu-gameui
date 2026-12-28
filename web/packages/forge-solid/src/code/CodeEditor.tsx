// Port of components/code/CodeEditor.jsx (Forge DS snapshot 1797569150-6948).
//
// Source editor: CodeView's gutter and inks at body size (12/18), with a transparent textarea laid
// exactly over the highlighted text, as wgpu-gameui's text_area_syntax draws one buffer twice.
// Keys: Tab / Shift-Tab indent (lines too), Enter keeps indent and opens blocks, brackets and
// quotes auto-close, Backspace eats a pair or an indent step, Ctrl-Space completes.
//
// Deviation (scale): upstream tokenizes and splits the whole text, and builds a row per line, on
// every keystroke. Here the text lives in a CodeDoc (only what an edit touched is re-split and
// re-tokenized, and completion's word index is kept up to date the same way), and only the rows
// the box shows (plus `OVERSCAN_ROWS` each side) are mounted, absolutely placed over a wrapper as
// tall as every line; the wrapper's width comes from the longest line (`ch` units), since rows
// that aren't mounted can't size it. The textarea still holds the whole text, as upstream, so a
// text too large for one is held back behind a question (`CodeEditor`, around `Editor`).

import { createMemo, createSelector, createSignal, For, type JSX, mergeProps, onCleanup, onMount, Show, untrack } from "solid-js";
import { NO_LAYOUT_VIEW } from "../foundation/virtual.ts";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { keepControlled } from "../forms/wellStyle.ts";
import { fmtSize } from "../dialogs/fileKit.tsx";
import { Button } from "../keys/Button.tsx";
import { Icon } from "../keys/Icon.tsx";
import { CodeDoc } from "./codeDoc.ts";
import { type CodeLanguage, type CodeSquiggle, codeGutter, GUT, MARKS, paintTokens } from "./CodeView.tsx";
import { KEYWORDS, LANG_LABEL } from "./syntax.ts";

const LH = 18;
const PADY = 6;
const PADX = 12;
/** Rows mounted beyond each edge of the box. */
export const OVERSCAN_ROWS = 12;
/**
 * The largest text opened without asking. Near either limit a keystroke takes Chromium 0.1 to 0.2 s
 * to edit and repaint (docs/design/forge-web.md, "Performance").
 */
export const LARGE_CHARS = 5_000_000;
export const LARGE_LINES = 150_000;
const OPEN: Record<string, string> = { "(": ")", "[": "]", "{": "}", '"': '"', "'": "'", "`": "`" };
const KIND: Record<string, [string, string]> = {
  function: ["fn", "--syn-function"],
  keyword: ["kw", "--syn-keyword"],
  type: ["ty", "--syn-type"],
  field: ["fd", "--syn-symbol"],
  constant: ["k", "--syn-literal"],
  variable: ["v", "--syn-variable"],
};

export interface CodeDiagnostic {
  /** 1-based line. */
  line: number;
  /** 1-based start column. */
  col?: number;
  /** 1-based exclusive end column; defaults to the end of the word at col. */
  end?: number;
  severity?: "error" | "warning" | "info";
  message: string;
  /** Short code shown before the message: "E0425". */
  code?: string;
}

export interface CodeCompletion {
  label: string;
  kind?: "function" | "keyword" | "type" | "field" | "constant" | "variable";
  /** Right-aligned hint: a signature or type. */
  detail?: string;
}

/** Syntax-highlighted source editor: gutter, current line, auto-indent, auto-close, diagnostics with squiggles, completion popup, status strip.
 *
 * The rows are virtualised, but the text is edited in a `<textarea>` holding all of it, so the
 * browser's time per keystroke grows with the document. A text past `LARGE_CHARS` or `LARGE_LINES`
 * isn't opened until the user agrees to that. To show a long text without editing it, use CodeView. */
export interface CodeEditorProps {
  value?: string;
  defaultValue?: string;
  onChange?: (value: string) => void;
  language?: CodeLanguage;
  diagnostics?: CodeDiagnostic[];
  /** Extra completion items; language keywords and document identifiers are always offered. */
  completions?: (string | CodeCompletion)[];
  tabSize?: number;
  readOnly?: boolean;
  placeholder?: string;
  /** Default 260. */
  height?: number | string;
  /** Bottom strip: problem counts (click → next), Ln/Col, indent, language. Default true. */
  status?: boolean;
  /** Auto-close brackets and quotes. Default true. */
  autoClose?: boolean;
  /** React-form style for the box, applied last. */
  style?: SxStyle;
}

type Diag = CodeDiagnostic & CodeSquiggle & { severity: "error" | "warning" | "info" };
interface Completion {
  from: number;
  pre: string;
  items: CodeCompletion[];
  i: number;
}
interface Tip {
  d: Diag;
  line: number;
  gutter?: boolean;
}

function norm(diags: readonly CodeDiagnostic[], raw: readonly string[]): Diag[] {
  return diags.map((d) => {
    const line = raw[d.line - 1] || "";
    const a = Math.max(0, (d.col || 1) - 1);
    const b = d.end ? d.end - 1 : a + (/^\w+/.exec(line.slice(a)) || ["x"])[0].length;
    return { severity: "error", ...d, a, b: Math.max(b, a + 1) } as Diag;
  });
}

const NO_DIAGS: Diag[] = [];
const sameDiags = (x: readonly Diag[], y: readonly Diag[]): boolean =>
  x.length === y.length &&
  x.every((d, k) => {
    const o = y[k];
    return d.a === o.a && d.b === o.b && d.severity === o.severity && d.message === o.message && d.code === o.code;
  });
const statButton: SxStyle = {
  display: "flex",
  alignItems: "center",
  gap: "4px",
  background: "none",
  border: "none",
  padding: 0,
  font: "inherit",
  cursor: "default",
};

/** The box around the editor, and around the question asked before a large text opens. */
const boxStyle = (height: number | string, focus: boolean, style: SxStyle | undefined) =>
  sx(
    {
      display: "flex",
      flexDirection: "column",
      height: typeof height === "number" ? `${height}px` : height,
      background: "var(--code-bg)",
      border: `1px solid ${focus ? "var(--accent)" : "var(--well-border)"}`,
      borderRadius: "var(--radius)",
      boxShadow: focus ? "var(--well-focus-ring)" : "var(--well-inset-row)",
      overflow: "hidden",
      fontFamily: "var(--font-mono)",
    },
    style,
  );
const HEIGHT = 260;

interface LargeText {
  chars: number;
  lines: number;
}

/** The size of `text` when it is past a limit, else null. */
function largeText(text: string): LargeText | null {
  // n characters make at most n + 1 lines.
  if (text.length < LARGE_LINES) return null;
  let lines = 1;
  for (let k = text.indexOf("\n"); k >= 0; k = text.indexOf("\n", k + 1)) lines++;
  return text.length > LARGE_CHARS || lines > LARGE_LINES ? { chars: text.length, lines } : null;
}

/** Asked in place of the editor, so that nothing of the text is laid out before the answer. */
function LargeTextQuestion(props: { size: LargeText; height: number | string; style?: SxStyle; onOpen: () => void }): JSX.Element {
  const lines = () => `${props.size.lines.toLocaleString("en-US")} ${props.size.lines === 1 ? "line" : "lines"}`;
  return (
    <div data-code-large="" style={boxStyle(props.height, false, props.style)}>
      <div
        style={sx({
          margin: "auto",
          maxHeight: "100%",
          overflow: "auto",
          boxSizing: "border-box",
          padding: "10px 14px",
          display: "flex",
          flexDirection: "column",
          alignItems: "center",
          gap: "8px",
          fontFamily: "var(--font-sans)",
          textAlign: "center",
        })}
      >
        <span style={sx({ color: "var(--warn-meta)" })}>
          <Icon name="warning" size={24} />
        </span>
        <span style={sx({ fontSize: "var(--text-menu)", color: "var(--ink-tab)" })}>This text is very large</span>
        <span style={sx({ fontSize: "var(--text-dense)", lineHeight: 1.5, color: "var(--ink-caption)", textWrap: "pretty" })}>
          {fmtSize(props.size.chars)}, {lines()}. You can open it here, but your browser may become extremely slow.
        </span>
        <Button onClick={() => props.onOpen()}>Open anyway</Button>
      </div>
    </div>
  );
}

export function CodeEditor(props: CodeEditorProps): JSX.Element {
  // Only a text the editor is given is asked about. One the user typed or pasted here stays open:
  // `typed` is the last text the editor gave out, so the owner handing it back is no news.
  let typed: string | undefined;
  let agreed = false;
  const [answer, setAnswer] = createSignal(0);
  const held = createMemo<LargeText | null>((prev) => {
    answer();
    const text = props.value ?? untrack(() => props.defaultValue) ?? "";
    if (!prev && text === typed) return null;
    const size = largeText(text);
    // Agreeing holds while the text stays large (an owner that reformats it, say).
    if (!size) agreed = false;
    return agreed ? null : size;
  }, null);
  const editor = mergeProps(props, {
    onChange: (s: string) => {
      typed = s;
      props.onChange?.(s);
    },
  });
  return (
    <Show when={held()} fallback={<Editor {...editor} takeFocus={agreed} />}>
      {(size) => (
        <LargeTextQuestion
          size={size()}
          height={props.height ?? HEIGHT}
          style={props.style}
          onOpen={() => {
            agreed = true;
            setAnswer((n) => n + 1);
          }}
        />
      )}
    </Show>
  );
}

/** `takeFocus`: the button that opened it had the focus, and is gone. */
function Editor(rawProps: CodeEditorProps & { takeFocus?: boolean }): JSX.Element {
  const props = mergeProps(
    {
      defaultValue: "",
      language: "plain" as CodeLanguage,
      diagnostics: [] as CodeDiagnostic[],
      completions: [] as (string | CodeCompletion)[],
      tabSize: 4,
      readOnly: false,
      height: HEIGHT as number | string,
      status: true,
      autoClose: true,
    },
    rawProps,
  );
  const [own, setOwn] = createSignal(untrack(() => props.defaultValue));
  const v = () => (props.value != null ? props.value : own());
  let ta: HTMLTextAreaElement | undefined;
  let box: HTMLDivElement | undefined;
  let probe: HTMLSpanElement | undefined;
  let busy = false;
  const [cw, setCw] = createSignal(7.2);
  const [car, setCar] = createSignal({ line: 0, col: 0, sel: 0 });
  const [focus, setFocus] = createSignal(false);
  const [ac, setAc] = createSignal<Completion | null>(null);
  const [tip, setTip] = createSignal<Tip | null>(null);
  const unit = () => " ".repeat(props.tabSize);

  const doc = new CodeDoc(untrack(v), untrack(() => props.language), untrack(() => props.tabSize));
  let edits = 0;
  // Bumped whenever the doc changes; every reader of the doc reads it first.
  const version = createMemo(() => {
    doc.setLang(props.language);
    doc.setTabSize(props.tabSize);
    doc.update(v());
    return ++edits;
  });
  const count = createMemo(() => {
    version();
    return doc.count;
  });
  const diags = createMemo(() => {
    version();
    return norm(props.diagnostics, doc.lines);
  });
  const byLine = createMemo(() => {
    const m = new Map<number, Diag[]>();
    for (const d of diags()) {
      const l = m.get(d.line);
      if (l) l.push(d);
      else m.set(d.line, [d]);
    }
    return m;
  });

  // The rows the box shows.
  // `laid` is whether the box has layout (jsdom and hidden boxes don't).
  const [view, setView] = createSignal(
    { top: 0, h: NO_LAYOUT_VIEW, laid: false },
    { equals: (a, b) => a.top === b.top && a.h === b.h && a.laid === b.laid },
  );
  const measure = () => {
    if (!box) return;
    const h = box.clientHeight;
    setView({ top: box.scrollTop, h: h > 0 ? h : NO_LAYOUT_VIEW, laid: h > 0 });
  };
  const shown = createMemo(() => {
    const n = count();
    const { top, h } = view();
    const lo = Math.max(0, Math.min(n, Math.floor((top - PADY) / LH) - OVERSCAN_ROWS));
    const hi = Math.max(lo, Math.min(n, Math.ceil((top + h - PADY) / LH) + OVERSCAN_ROWS));
    const out = new Array<number>(hi - lo);
    for (let k = 0; k < out.length; k++) out[k] = lo + k;
    return out;
  });

  onMount(() => {
    const m = () => {
      if (probe) setCw(probe.getBoundingClientRect().width / 40 || 7.2);
    };
    if (rawProps.takeFocus && ta) {
      // Focusing scrolls to the caret, and a fresh textarea's is at the end.
      ta.setSelectionRange(0, 0);
      ta.focus();
    }
    m();
    document.fonts?.ready.then(m);
    measure();
    const ro = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    if (box) ro?.observe(box);
    // Deviation: upstream measures the character width once (and when fonts load); a theme or
    // density switch changes --text-body, so the probe is watched and hover columns and the
    // completion popup follow the new width.
    const rp = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(m);
    if (probe) rp?.observe(probe);
    onCleanup(() => {
      ro?.disconnect();
      rp?.disconnect();
    });
  });

  const sync = () => {
    const t = ta;
    if (!t) return;
    const p = t.selectionStart;
    const val = t.value;
    const ls = val.lastIndexOf("\n", p - 1) + 1;
    let line: number;
    // After an input the doc holds the textarea's text (the owner's value, or ours): find the
    // line by its offsets. The length check stands in for comparing 3 MB on every caret move.
    if (untrack(version) && doc.text.length === val.length) line = doc.lineOf(p);
    else {
      line = 0;
      for (let k = val.indexOf("\n"); k >= 0 && k < p; k = val.indexOf("\n", k + 1)) line++;
    }
    setCar({ line, col: p - ls, sel: t.selectionEnd - p });
  };
  const commit = (s: string) => {
    if (props.value == null) setOwn(s);
    props.onChange?.(s);
  };
  const put = (text: string, s?: number, e?: number) => {
    const t = ta as HTMLTextAreaElement;
    busy = true;
    t.focus();
    if (s != null) t.setSelectionRange(s, e != null ? e : s);
    const ok =
      text === ""
        ? t.selectionStart === t.selectionEnd || document.execCommand("delete")
        : document.execCommand("insertText", false, text);
    if (!ok) {
      t.setRangeText(text, t.selectionStart, t.selectionEnd, "end");
      commit(t.value);
      keepControlled(t, props.value);
    }
    busy = false;
  };
  const caretTo = (p: number) => {
    ta?.setSelectionRange(p, p);
    sync();
  };

  const suggest = (force?: boolean) => {
    const t = ta as HTMLTextAreaElement;
    const p = t.selectionStart;
    if (t.selectionEnd !== p) return setAc(null);
    const pre = (/[A-Za-z_]\w*$/.exec(t.value.slice(t.value.lastIndexOf("\n", p - 1) + 1, p)) || [""])[0];
    if (!pre && !force) return setAc(null);
    const lo = pre.toLowerCase();
    const seen = new Set<string>();
    const items: CodeCompletion[] = [];
    const add = (o: CodeCompletion) => {
      if (seen.has(o.label)) return;
      seen.add(o.label);
      if (items.length < 8 && o.label.toLowerCase().startsWith(lo) && o.label !== pre) items.push(o);
    };
    for (const c of props.completions) add(typeof c === "string" ? { label: c, kind: "variable" } : c);
    for (const k of KEYWORDS[props.language] || []) add({ label: k, kind: "keyword" });
    // The document's identifiers, from the word index rather than a scan of the whole text.
    if (items.length < 8) {
      version();
      for (const k of doc.identifiersFrom(pre, 8 - items.length, seen)) items.push({ label: k, kind: "variable" });
    }
    setAc(items.length ? { from: p - pre.length, pre, items, i: 0 } : null);
  };
  const accept = (o: CodeCompletion) => {
    const t = ta as HTMLTextAreaElement;
    const a = ac();
    if (!a) return;
    const end = t.selectionStart;
    const call = o.kind === "function" && t.value[end] !== "(";
    put(o.label + (call ? "()" : ""), a.from, end);
    if (call) caretTo(t.selectionStart - 1);
    setAc(null);
  };

  const change = (e: InputEvent & { currentTarget: HTMLTextAreaElement }) => {
    commit(e.currentTarget.value);
    keepControlled(e.currentTarget, props.value);
    if (busy) return;
    const it = e.inputType || "";
    const data = e.data || "";
    if ((it === "insertText" && /^\w+$/.test(data)) || (ac() && it.startsWith("delete"))) setTimeout(() => suggest(), 0);
    else setAc(null);
  };

  const key = (e: KeyboardEvent) => {
    const t = ta as HTMLTextAreaElement;
    const s = t.selectionStart;
    const en = t.selectionEnd;
    const val = t.value;
    const prev = val[s - 1];
    const next = val[s];
    const a = ac();
    if (a) {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        const d = e.key === "ArrowDown" ? 1 : -1;
        setAc({ ...a, i: (a.i + d + a.items.length) % a.items.length });
        return;
      }
      if (e.key === "Enter" || e.key === "Tab") {
        e.preventDefault();
        accept(a.items[a.i]);
        return;
      }
      if (e.key === "Escape") {
        e.preventDefault();
        setAc(null);
        return;
      }
    }
    if (props.readOnly) return;
    if (e.key === " " && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      suggest(true);
      return;
    }
    const tab = props.tabSize;
    const ls = val.lastIndexOf("\n", s - 1) + 1;
    if (e.key === "Tab") {
      e.preventDefault();
      const multi = val.slice(s, en).includes("\n");
      if (multi || e.shiftKey) {
        let le = val.indexOf("\n", en > s && val[en - 1] === "\n" ? en - 1 : en);
        if (le < 0) le = val.length;
        const strip = new RegExp(`^ {1,${tab}}`);
        const blk = val
          .slice(ls, le)
          .split("\n")
          .map((l) => (e.shiftKey ? l.replace(strip, "") : unit() + l))
          .join("\n");
        put(blk, ls, le);
        if (multi) t.setSelectionRange(ls, ls + blk.length);
        else caretTo(Math.max(ls, s + blk.length - (le - ls)));
      } else put(" ".repeat(tab - ((s - ls) % tab)));
      return;
    }
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      const head = val.slice(ls, s);
      const ind = (/^[ \t]*/.exec(head) as RegExpExecArray)[0];
      const h = head.trimEnd();
      const opens =
        /[{([]$/.test(h) ||
        (props.language === "lua" && (/\b(then|do|else|repeat)$/.test(h) || /\bfunction\b[^)]*\)$/.test(h)));
      if (opens && next && ")]}".includes(next) && en === s) {
        put(`\n${ind}${unit()}\n${ind}`);
        caretTo(s + 1 + ind.length + unit().length);
      } else put(`\n${ind}${opens ? unit() : ""}`);
      return;
    }
    if (props.autoClose && !e.ctrlKey && !e.metaKey && !e.altKey) {
      if (OPEN[e.key] && en > s) {
        e.preventDefault();
        const sel = val.slice(s, en);
        put(e.key + sel + OPEN[e.key]);
        t.setSelectionRange(s + 1, s + 1 + sel.length);
        return;
      }
      if (e.key.length === 1 && ")]}\"'`".includes(e.key) && next === e.key && en === s) {
        e.preventDefault();
        caretTo(s + 1);
        return;
      }
      if (OPEN[e.key] && en === s) {
        const quote = OPEN[e.key] === e.key;
        if (!(quote && (/\w/.test(prev || "") || /\w/.test(next || "") || (e.key === "'" && props.language === "rust")))) {
          e.preventDefault();
          put(e.key + OPEN[e.key]);
          caretTo(s + 1);
          return;
        }
      }
      if (e.key === "Backspace" && en === s && prev && OPEN[prev] === next) {
        e.preventDefault();
        put("", s - 1, s + 1);
        return;
      }
    }
    if (e.key === "Backspace" && en === s && s > ls && /^ +$/.test(val.slice(ls, s))) {
      e.preventDefault();
      put("", s - ((s - ls) % tab || tab), s);
    }
  };

  const hover = (e: MouseEvent) => {
    const r = (ta as HTMLTextAreaElement).getBoundingClientRect();
    const ln = Math.floor((e.clientY - r.top - PADY) / LH) + 1;
    const col = Math.floor((e.clientX - r.left) / cw());
    const d = (byLine().get(ln) || NO_DIAGS).find((q) => col >= q.a && col < q.b);
    setTip((t) => (d ? (t && t.d === d ? t : { d, line: ln }) : t?.gutter ? t : null));
  };
  const jump = (sev: string) => {
    const list = diags()
      .filter((d) => d.severity === sev)
      .sort((x, y) => x.line - y.line || x.a - y.a);
    if (!list.length) return;
    const c = car();
    const d = list.find((q) => q.line - 1 > c.line || (q.line - 1 === c.line && q.a > c.col)) || list[0];
    const p = (doc.starts[Math.min(d.line - 1, doc.count - 1)] ?? 0) + d.a;
    ta?.focus();
    caretTo(p);
    if (box) box.scrollTop = Math.max(0, PADY + (d.line - 1) * LH - box.clientHeight / 2);
  };

  const below = (line: number, h: number): SxStyle => {
    // From the measured view: reading the box here would force a layout of the whole text.
    const w = view();
    const bottom = w.laid ? w.top + w.h : Number.POSITIVE_INFINITY;
    const top = PADY + line * LH + 2;
    return top + h > bottom
      ? { top: `${PADY + (line - 1) * LH - 2}px`, transform: "translateY(-100%)" }
      : { top: `${top}px` };
  };
  const showCur = () => focus() && car().sel === 0;
  const isCur = createSelector(() => (showCur() ? car().line : -1));
  const nErr = () => diags().filter((d) => d.severity === "error").length;
  const nWarn = () => diags().filter((d) => d.severity === "warning").length;
  const acCol = () => {
    const a = ac();
    return a ? a.from - (v().lastIndexOf("\n", a.from - 1) + 1) : 0;
  };
  const tipSv = () => {
    const t = tip();
    return t ? MARKS[t.d.severity] || MARKS.error : MARKS.error;
  };

  const row = (i: number) => {
    const n = i + 1;
    // A row's diagnostics, unchanged (so its tokens aren't repainted) unless they really changed.
    const ds = createMemo(() => byLine().get(n) || NO_DIAGS, NO_DIAGS, { equals: sameDiags });
    const worst = () => ds().find((d) => d.severity === "error") || ds()[0];
    const sv = () => {
      const w = worst();
      return w ? MARKS[w.severity] || MARKS.error : undefined;
    };
    const wash = () => {
      const s = sv();
      return s?.row ? s.row : isCur(i) ? "var(--code-line-current)" : null;
    };
    const numberInk = () => {
      const s = sv();
      return s ? s.ink : isCur(i) ? "var(--code-number-current)" : "var(--code-number)";
    };
    const toks = createMemo(() => {
      version();
      return doc.tokens(i);
    });
    const placeholder = () => i === 0 && !v() && props.placeholder;
    const enter = () => {
      const w = worst();
      if (w) setTip({ d: w, line: n, gutter: true });
    };
    const leave = () => {
      if (worst()) setTip(null);
    };
    return (
      <div
        data-code-row={i}
        style={sx({
          position: "absolute",
          left: 0,
          right: 0,
          top: `${PADY + i * LH}px`,
          display: "flex",
          height: `${LH}px`,
          background: wash() || "transparent",
        })}
      >
        <span onMouseEnter={enter} onMouseLeave={leave} style={sx(codeGutter(wash(), numberInk()))}>
          <Show when={sv()}>
            {(s) => (
              <span
                style={sx({
                  position: "absolute",
                  left: "5px",
                  top: "50%",
                  width: "5px",
                  height: "5px",
                  marginTop: "-2.5px",
                  borderRadius: "50%",
                  background: s().ink,
                  boxShadow: `0 0 4px ${s().ink}`,
                })}
              />
            )}
          </Show>
          {n}
        </span>
        <span style={sx({ whiteSpace: "pre", paddingRight: `${PADX}px` })}>
          <Show when={placeholder()} fallback={paintTokens(toks(), ds())}>
            <span style={{ color: "var(--ink-dim)" }}>{props.placeholder}</span>
          </Show>
        </span>
      </div>
    );
  };

  const wrapperStyle = () => {
    version();
    return sx({
      position: "relative",
      // Unmounted rows can't size the wrapper: it is as wide as the longest line and as tall as
      // every line.
      width: `max(100%, calc(${GUT + PADX}px + ${doc.maxCols + 1}ch))`,
      minHeight: "100%",
      height: `${2 * PADY + count() * LH}px`,
      boxSizing: "border-box",
      fontSize: "var(--text-body)",
      lineHeight: `${LH}px`,
      tabSize: props.tabSize,
    });
  };

  const popup = () => {
    const a = ac() as Completion;
    return (
      <div
        onMouseDown={(e) => e.preventDefault()}
        style={sx(
          {
            position: "absolute",
            zIndex: 5,
            left: `${Math.max(4, GUT + acCol() * cw() - 31)}px`,
            minWidth: "220px",
            padding: "3px",
            background: "var(--surface-dropdown)",
            border: "1px solid var(--edge-sheet)",
            borderRadius: "var(--radius)",
            boxShadow: "var(--shadow-dropdown)",
            fontSize: "var(--text-dense)",
            lineHeight: "20px",
          },
          below(car().line + 1, a.items.length * 20 + 8),
        )}
      >
        <For each={a.items}>
          {(o, k) => {
            const on = () => k() === ac()?.i;
            const kind = KIND[o.kind || "variable"] || KIND.variable;
            return (
              <div
                data-code-completion={o.label}
                onMouseEnter={() => {
                  const cur = ac();
                  if (cur) setAc({ ...cur, i: k() });
                }}
                onClick={() => accept(o)}
                style={sx({
                  display: "flex",
                  alignItems: "center",
                  gap: "6px",
                  height: "20px",
                  padding: "0 6px",
                  borderRadius: "2px",
                  cursor: "default",
                  background: on() ? "var(--accent)" : "transparent",
                  color: on() ? "var(--ink-on-accent)" : "var(--ink-menu)",
                })}
              >
                <span
                  style={sx({
                    width: "18px",
                    flex: "none",
                    textAlign: "center",
                    fontSize: "var(--text-caption)",
                    color: on() ? "var(--ink-on-accent-2)" : `var(${kind[1]})`,
                  })}
                >
                  {kind[0]}
                </span>
                <span style={{ flex: 1, "white-space": "pre" }}>
                  <span style={{ "font-weight": 600, color: on() ? "inherit" : "var(--ink-max)" }}>
                    {o.label.slice(0, a.pre.length)}
                  </span>
                  {o.label.slice(a.pre.length)}
                </span>
                <Show when={o.detail}>
                  <span
                    style={{
                      "font-size": "var(--text-meta)",
                      color: on() ? "var(--ink-on-accent-2)" : "var(--ink-caption)",
                    }}
                  >
                    {o.detail}
                  </span>
                </Show>
              </div>
            );
          }}
        </For>
      </div>
    );
  };

  const tipBox = () => {
    const t = tip() as Tip;
    return (
      <div
        data-code-tip=""
        style={sx(
          {
            position: "absolute",
            zIndex: 6,
            left: `${t.gutter ? 4 : GUT + t.d.a * cw()}px`,
            width: "max-content",
            maxWidth: "380px",
            padding: "5px 8px",
            pointerEvents: "none",
            background: "var(--surface-tooltip)",
            border: "1px solid var(--edge-sheet)",
            borderRadius: "var(--radius)",
            boxShadow: "var(--shadow-tooltip)",
            fontFamily: "var(--font-sans)",
            fontSize: "var(--text-row)",
            lineHeight: 1.45,
            color: "var(--ink-value)",
            whiteSpace: "normal",
          },
          below(t.line, 40),
        )}
      >
        <span
          style={sx({
            fontFamily: "var(--font-mono)",
            fontSize: "var(--text-caption)",
            letterSpacing: "var(--track-badge)",
            textTransform: "uppercase",
            color: tipSv().ink,
            marginRight: "7px",
          })}
        >
          {tipSv().label}
          {t.d.code ? ` ${t.d.code}` : ""}
        </span>
        {t.d.message}
      </div>
    );
  };

  return (
    <div style={boxStyle(props.height, focus(), props.style)}>
      <div
        ref={box}
        onScroll={() => {
          setTip(null);
          measure();
        }}
        style={sx({ flex: 1, minHeight: 0, overflow: "auto", position: "relative", scrollbarWidth: "thin" })}
      >
        <div style={wrapperStyle()}>
          <For each={shown()}>{(i) => row(i)}</For>
          <textarea
            ref={ta}
            class="forge-code-input"
            value={v()}
            readOnly={props.readOnly}
            spellcheck={false}
            autocapitalize="off"
            autocomplete="off"
            autocorrect="off"
            wrap="off"
            aria-label={`${LANG_LABEL[props.language] || "Code"} editor`}
            onInput={change}
            onKeyDown={key}
            onKeyUp={(e) => {
              sync();
              if (/^(ArrowLeft|ArrowRight|Home|End|PageUp|PageDown)$/.test(e.key)) setAc(null);
            }}
            onMouseDown={() => setAc(null)}
            onSelect={sync}
            onFocus={() => {
              setFocus(true);
              sync();
            }}
            onBlur={() => {
              setFocus(false);
              setAc(null);
            }}
            onMouseMove={hover}
            onMouseLeave={() => setTip((t) => (t?.gutter ? t : null))}
            style={sx({
              position: "absolute",
              zIndex: 1,
              top: 0,
              left: `${GUT}px`,
              width: `calc(100% - ${GUT}px)`,
              height: "100%",
              margin: 0,
              padding: `${PADY}px ${PADX}px ${PADY}px 0`,
              boxSizing: "border-box",
              border: "none",
              outline: "none",
              resize: "none",
              overflow: "hidden",
              background: "transparent",
              color: "transparent",
              caretColor: "var(--code-caret)",
              font: "inherit",
              lineHeight: `${LH}px`,
              whiteSpace: "pre",
              tabSize: props.tabSize,
            })}
          />
          <Show when={ac() && focus()}>{popup()}</Show>
          <Show when={tip()}>{tipBox()}</Show>
        </div>
        <span
          ref={probe}
          aria-hidden="true"
          style={sx({ position: "absolute", visibility: "hidden", whiteSpace: "pre", fontSize: "var(--text-body)", top: 0, left: 0 })}
        >
          {"0".repeat(40)}
        </span>
      </div>
      <Show when={props.status}>
        <div
          style={sx({
            display: "flex",
            alignItems: "center",
            gap: "12px",
            height: "20px",
            flex: "none",
            padding: "0 9px",
            borderTop: "1px solid var(--edge-hard)",
            background: "var(--surface-status-opaque)",
            boxShadow: "inset 0 1px 0 rgba(255,255,255,0.05)",
            fontSize: "var(--text-meta)",
            color: "var(--ink-muted)",
            userSelect: "none",
          })}
        >
          <button
            onClick={() => jump("error")}
            title="Next error"
            style={sx(statButton, { color: nErr() ? "var(--danger-text)" : "var(--ink-muted)" })}
          >
            <Icon name="x-circle" size={12} />
            {nErr()}
          </button>
          <button
            onClick={() => jump("warning")}
            title="Next warning"
            style={sx(statButton, { color: nWarn() ? "var(--warn-meta)" : "var(--ink-muted)" })}
          >
            <Icon name="warning" size={12} />
            {nWarn()}
          </button>
          <span style={{ flex: 1 }} />
          <span data-code-caret="">
            Ln {car().line + 1}, Col {car().col + 1}
            {car().sel ? ` (${car().sel} selected)` : ""}
          </span>
          <span>Spaces: {props.tabSize}</span>
          <span style={{ color: "var(--ink-2)" }}>{LANG_LABEL[props.language] || props.language}</span>
        </div>
      </Show>
    </div>
  );
}
