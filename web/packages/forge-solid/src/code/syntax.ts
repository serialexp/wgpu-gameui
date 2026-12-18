// Port of components/code/syntax.js (Forge DS snapshot 1797569150-6948).
//
// Small regex highlighter for the browser mock. Production uses wgpu-gameui's tree-sitter
// SyntaxHighlighting; categories here are its capture names so the inks line up.
//
// `tokenize` is upstream's whole-source scanner, kept as written: it is the reference the
// line scanner below is tested against. Deviation: the components tokenize a line at a time
// (`tokenizeLine`), carrying the scanner's state from one line to the next, so an edit
// re-scans the lines it touched instead of the document (see `codeDoc.ts`).

export type SyntaxCategory =
  | "comment"
  | "string"
  | "number"
  | "boolean"
  | "keyword"
  | "function"
  | "type"
  | "constant"
  | "attribute"
  | "property"
  | "label"
  | "parameter"
  | "operator"
  | "punctuation"
  | "variable";

/** One painted run: its text and category (null for whitespace and plain text). */
export type SyntaxToken = [string, SyntaxCategory | null];

interface Lang {
  kw: Set<string>;
  lit: Set<string>;
  ty: Set<string>;
  line?: string;
  block?: boolean;
  long?: boolean;
  str: string;
  char?: boolean;
  attr?: RegExp;
  macro?: boolean;
  fnKw?: string;
  json?: boolean;
}

const K = (s: string) => new Set(s ? s.split(" ") : []);
const LANG: Record<string, Lang> = {
  rust: {
    kw: K(
      "as async await break const continue crate dyn else enum extern fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait type unsafe use where while",
    ),
    lit: K("true false"),
    ty: K("i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 bool char str"),
    line: "//",
    block: true,
    str: '"',
    char: true,
    attr: /#!?\[[^\]\n]*\]/y,
    macro: true,
    fnKw: "fn",
  },
  lua: {
    kw: K("and break do else elseif end for function goto if in local not or repeat return then until while"),
    lit: K("true false nil"),
    ty: K(""),
    line: "--",
    long: true,
    str: "\"'",
    fnKw: "function",
  },
  wgsl: {
    kw: K(
      "fn let var const struct return if else for loop break continue continuing switch case default discard while override alias enable",
    ),
    lit: K("true false"),
    ty: K(
      "f16 f32 i32 u32 bool vec2 vec3 vec4 vec2f vec3f vec4f vec2i vec3i vec4i vec2u vec3u vec4u mat2x2 mat3x3 mat4x4 mat2x2f mat3x3f mat4x4f array ptr atomic sampler sampler_comparison texture_2d texture_3d texture_cube texture_depth_2d texture_storage_2d",
    ),
    line: "//",
    block: true,
    str: "",
    attr: /@\w+/y,
    fnKw: "fn",
  },
  js: {
    kw: K(
      "async await break case catch class const continue debugger default delete do else export extends finally for from function if import in instanceof let new of return super switch this throw try typeof var void while with yield",
    ),
    lit: K("true false null undefined NaN Infinity"),
    ty: K(""),
    line: "//",
    block: true,
    str: "\"'`",
    fnKw: "function",
  },
  json: { kw: K(""), lit: K("true false null"), ty: K(""), str: '"', json: true },
};
LANG.ts = LANG.js;

export const LANG_LABEL: Record<string, string> = {
  rust: "Rust",
  lua: "Lua",
  wgsl: "WGSL",
  js: "JavaScript",
  ts: "TypeScript",
  json: "JSON",
  plain: "Plain text",
};

const STR: Record<string, RegExp> = {
  '"': /"(?:\\.|[^"\\\n])*"?/y,
  "'": /'(?:\\.|[^'\\\n])*'?/y,
  "`": /`(?:\\[\s\S]|[^`\\])*`?/y,
};
const LINE = /[^\n]*/y;
const BLOCK = /\/\*[\s\S]*?(?:\*\/|$)/y;
const LONG_C = /--\[(=*)\[[\s\S]*?(?:\]\1\]|$)/y;
const LONG_S = /\[(=*)\[[\s\S]*?(?:\]\1\]|$)/y;
const CHAR = /'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^'\\\n])'/y;
const LIFETIME = /'[A-Za-z_]\w*/y;
const NUM = /(?:0x[\da-fA-F_]+|0b[01_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?)[A-Za-z]*\d*/y;
const WORD = /[A-Za-z_]\w*/y;
const WS = /\s+/y;
const OP = /[+\-*/%=<>!&|^~?:.,;@#$\\]+/y;
const IDENT = /^[A-Za-z_]\w*$/;

function classify(L: Lang, w: string, src: string, i: number, end: number, last: string): SyntaxCategory {
  if (L.kw.has(w)) return "keyword";
  if (L.lit.has(w)) return "boolean";
  if (last === L.fnKw) return "function";
  if (L.macro && src[end] === "!") return "function";
  if (L.ty.has(w)) return "type";
  if (/^[A-Z][A-Z0-9_]+$/.test(w)) return "constant";
  if (/^[A-Z]/.test(w)) return "type";
  let j = end;
  while (src[j] === " ") j++;
  if (src[j] === "(" || (L.macro && src.startsWith("::<", j))) return "function";
  if (src[i - 1] === ".") return "property";
  return "variable";
}

/** Upstream's whole-source scanner → lines of tokens. The reference for `tokenizeLine`. */
export function tokenize(src: string, lang: string): SyntaxToken[][] {
  const L = LANG[lang];
  const toks: SyntaxToken[] = [];
  if (!L) return split([[src, null]]);
  let i = 0;
  let last = "";
  const at = (re: RegExp) => {
    re.lastIndex = i;
    const m = re.exec(src);
    return m ? m[0] : null;
  };
  while (i < src.length) {
    const ch = src[i];
    let m: string | null;
    let c: SyntaxCategory | null;
    if (L.long && (m = at(LONG_C))) c = "comment";
    else if (L.line && src.startsWith(L.line, i)) {
      m = at(LINE) as string;
      c = "comment";
    } else if (L.block && src.startsWith("/*", i)) {
      m = at(BLOCK) as string;
      c = "comment";
    } else if (L.long && (m = at(LONG_S))) c = "string";
    else if (L.str.includes(ch)) {
      m = at(STR[ch]) as string;
      c = L.json && /^\s*:/.test(src.slice(i + m.length, i + m.length + 8)) ? "property" : "string";
    } else if (L.char && (m = at(CHAR))) c = "string";
    else if (L.char && (m = at(LIFETIME))) c = "label";
    else if (L.attr && (m = at(L.attr))) c = "attribute";
    else if ((m = at(NUM))) c = "number";
    else if ((m = at(WORD))) c = classify(L, m, src, i, i + m.length, last);
    else if ((m = at(WS))) c = null;
    else if ((m = at(OP))) c = "operator";
    else {
      m = ch;
      c = "punctuation";
    }
    toks.push([m, c]);
    if (c !== null) last = IDENT.test(m) ? m : "";
    i += m.length;
  }
  return split(toks);
}

function split(toks: SyntaxToken[]): SyntaxToken[][] {
  const lines: SyntaxToken[][] = [[]];
  for (const [t, c] of toks) {
    t.split("\n").forEach((p, k) => {
      if (k) lines.push([]);
      if (p) lines[lines.length - 1].push([p, c]);
    });
  }
  return lines;
}

const COL: Record<string, string> = {
  comment: "comment",
  string: "string",
  number: "literal",
  boolean: "literal",
  keyword: "keyword",
  function: "function",
  type: "type",
  constant: "type",
  attribute: "type",
  property: "symbol",
  label: "symbol",
  parameter: "symbol",
  operator: "operator",
  punctuation: "operator",
  variable: "variable",
};
const INK: Record<string, string> = Object.fromEntries(Object.entries(COL).map(([k, v]) => [k, `var(--syn-${v})`]));
const PLAIN_INK = "var(--syn-variable)";
/** The ink a category paints in (`--syn-*`); plain text and whitespace in the variable ink. */
export const synColor = (c: SyntaxCategory | null): string => (c && INK[c]) || PLAIN_INK;

export const KEYWORDS: Record<string, string[]> = Object.fromEntries(
  Object.entries(LANG).map(([k, L]) => [k, [...L.kw, ...L.lit]]),
);

/** Words of three or more characters, keywords and literals excluded, in first-occurrence order. */
export function identifiers(src: string, lang: string): string[] {
  const L = LANG[lang];
  const out = new Set<string>();
  for (const w of src.match(/[A-Za-z_]\w{2,}/g) || []) {
    if (!L || (!L.kw.has(w) && !L.lit.has(w))) out.add(w);
  }
  return [...out];
}

/** The identifiers on one line, in order, with repeats (for `CodeDoc`'s word index). */
export function lineWords(line: string, lang: string): string[] {
  const L = LANG[lang];
  const ws = line.match(/[A-Za-z_]\w{2,}/g);
  if (!ws) return [];
  return L ? ws.filter((w) => !L.kw.has(w) && !L.lit.has(w)) : ws;
}

// ---- Line scanner -------------------------------------------------------------------------

const MODE_NONE = 0;
const MODE_BLOCK = 1;
const MODE_LONG_C = 2;
const MODE_LONG_S = 3;
const MODE_TICK = 4;

/**
 * The scanner's state between two lines: inside which multi-line token (a block comment,
 * a Lua long comment or string with its `=` level, a template string), and the last
 * identifier-like token (upstream's `last`, which makes the word after `fn` a function).
 */
export interface LineState {
  readonly mode: number;
  readonly eq: string;
  readonly last: string;
}

export const LINE_START: LineState = { mode: MODE_NONE, eq: "", last: "" };

export const sameState = (a: LineState, b: LineState): boolean =>
  a.mode === b.mode && a.eq === b.eq && a.last === b.last;

const LONG_C_OPEN = /--\[(=*)\[/y;
const LONG_S_OPEN = /\[(=*)\[/y;
// Whitespace within the line: the line scanner never crosses a newline.
const WS_LINE = /[^\S\n]+/y;

/**
 * Where a multi-line token that is open at `from` closes on this line (the index just past its
 * closer), or -1 when it runs on past the line's end. `line` is the line's text, `from` an index
 * into it; `eof` says this is the source's last line.
 */
function closeOn(line: string, from: number, mode: number, eq: string, eof: boolean): number {
  if (mode === MODE_BLOCK) {
    const k = line.indexOf("*/", from);
    return k < 0 ? -1 : k + 2;
  }
  if (mode === MODE_LONG_C || mode === MODE_LONG_S) {
    const close = `]${eq}]`;
    const k = line.indexOf(close, from);
    return k < 0 ? -1 : k + close.length;
  }
  // Template string: a backslash escapes the next character, the newline included.
  let j = from;
  while (j < line.length) {
    const ch = line[j];
    if (ch === "\\") {
      if (j + 1 < line.length) j += 2;
      else if (eof) return j; // upstream's regex stops before a backslash with nothing after it
      else return -1; // escapes the newline: the string goes on
    } else if (ch === "`") return j + 1;
    else j++;
  }
  return -1;
}

/**
 * Tokenize one line: `src` is the whole source (look-ahead and look-behind read it as upstream
 * does), `ls` the line's start offset in it, `line` its text, `st` the state the previous line
 * ended in. The pieces equal `tokenize(src)`'s for that line.
 */
export function tokenizeLine(
  src: string,
  ls: number,
  line: string,
  lang: string,
  st: LineState,
): { toks: SyntaxToken[]; end: LineState } {
  const L = LANG[lang];
  if (!L) return { toks: line ? [[line, null]] : [], end: st };
  const le = ls + line.length;
  const eof = le >= src.length;
  const toks: SyntaxToken[] = [];
  let last = st.last;
  let i = ls;
  const at = (re: RegExp) => {
    re.lastIndex = i;
    const m = re.exec(src);
    return m ? m[0] : null;
  };
  // Open a multi-line token at `i`, its body starting `open` characters in: either it closes on
  // this line (returns its text) or the rest of the line is its first piece (returns null).
  const multi = (mode: number, eq: string, open: number, c: SyntaxCategory): string | null => {
    const close = closeOn(line, i - ls + open, mode, eq, eof);
    if (close >= 0) return line.slice(i - ls, close);
    toks.push([line.slice(i - ls), c]);
    return null;
  };
  if (st.mode !== MODE_NONE) {
    const c: SyntaxCategory = st.mode === MODE_LONG_S || st.mode === MODE_TICK ? "string" : "comment";
    const close = closeOn(line, 0, st.mode, st.eq, eof);
    if (close < 0) {
      if (line) toks.push([line, c]);
      return { toks, end: st };
    }
    if (close > 0) toks.push([line.slice(0, close), c]);
    i = ls + close;
  }
  const execAt = (re: RegExp) => {
    re.lastIndex = i;
    return re.exec(src);
  };
  while (i < le) {
    const ch = src[i];
    let m: string | null = null;
    let c: SyntaxCategory | null;
    let open: RegExpExecArray | null;
    if (L.long && (open = execAt(LONG_C_OPEN))) {
      const eq = open[1];
      m = multi(MODE_LONG_C, eq, open[0].length, "comment");
      if (m === null) return { toks, end: { mode: MODE_LONG_C, eq, last: "" } };
      c = "comment";
    } else if (L.line && src.startsWith(L.line, i)) {
      m = at(LINE) as string;
      c = "comment";
    } else if (L.block && src.startsWith("/*", i)) {
      m = multi(MODE_BLOCK, "", 2, "comment");
      if (m === null) return { toks, end: { mode: MODE_BLOCK, eq: "", last: "" } };
      c = "comment";
    } else if (L.long && (open = execAt(LONG_S_OPEN))) {
      const eq = open[1];
      m = multi(MODE_LONG_S, eq, open[0].length, "string");
      if (m === null) return { toks, end: { mode: MODE_LONG_S, eq, last: "" } };
      c = "string";
    } else if (L.str.includes(ch)) {
      if (ch === "`") {
        m = multi(MODE_TICK, "", 1, "string");
        if (m === null) return { toks, end: { mode: MODE_TICK, eq: "", last: "" } };
        c = "string";
      } else {
        m = at(STR[ch]) as string;
        c = L.json && /^\s*:/.test(src.slice(i + m.length, i + m.length + 8)) ? "property" : "string";
      }
    } else if (L.char && (m = at(CHAR))) c = "string";
    else if (L.char && (m = at(LIFETIME))) c = "label";
    else if (L.attr && (m = at(L.attr))) c = "attribute";
    else if ((m = at(NUM))) c = "number";
    else if ((m = at(WORD))) c = classify(L, m, src, i, i + m.length, last);
    else if ((m = at(WS_LINE))) c = null;
    else if ((m = at(OP))) c = "operator";
    else {
      m = ch;
      c = "punctuation";
    }
    toks.push([m, c]);
    if (c !== null) last = IDENT.test(m) ? m : "";
    i += m.length;
  }
  return { toks, end: last === st.last && st.mode === MODE_NONE ? st : { mode: MODE_NONE, eq: "", last } };
}
