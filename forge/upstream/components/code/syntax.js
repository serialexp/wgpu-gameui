// Small regex highlighter for the browser mock. Production uses wgpu-gameui's tree-sitter
// SyntaxHighlighting; categories here are its capture names so the inks line up.
const K = s => new Set(s ? s.split(" ") : []);
const LANG = {
  rust: { kw: K("as async await break const continue crate dyn else enum extern fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait type unsafe use where while"), lit: K("true false"), ty: K("i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 bool char str"), line: "//", block: true, str: '"', char: true, attr: /#!?\[[^\]\n]*\]/y, macro: true, fnKw: "fn" },
  lua: { kw: K("and break do else elseif end for function goto if in local not or repeat return then until while"), lit: K("true false nil"), ty: K(""), line: "--", long: true, str: "\"'", fnKw: "function" },
  wgsl: { kw: K("fn let var const struct return if else for loop break continue continuing switch case default discard while override alias enable"), lit: K("true false"), ty: K("f16 f32 i32 u32 bool vec2 vec3 vec4 vec2f vec3f vec4f vec2i vec3i vec4i vec2u vec3u vec4u mat2x2 mat3x3 mat4x4 mat2x2f mat3x3f mat4x4f array ptr atomic sampler sampler_comparison texture_2d texture_3d texture_cube texture_depth_2d texture_storage_2d"), line: "//", block: true, str: "", attr: /@\w+/y, fnKw: "fn" },
  js: { kw: K("async await break case catch class const continue debugger default delete do else export extends finally for from function if import in instanceof let new of return super switch this throw try typeof var void while with yield"), lit: K("true false null undefined NaN Infinity"), ty: K(""), line: "//", block: true, str: "\"'`", fnKw: "function" },
  json: { kw: K(""), lit: K("true false null"), ty: K(""), str: '"', json: true },
};
LANG.ts = LANG.js;
export const LANG_LABEL = { rust: "Rust", lua: "Lua", wgsl: "WGSL", js: "JavaScript", ts: "TypeScript", json: "JSON", plain: "Plain text" };

const STR = { '"': /"(?:\\.|[^"\\\n])*"?/y, "'": /'(?:\\.|[^'\\\n])*'?/y, "`": /`(?:\\[\s\S]|[^`\\])*`?/y };
const LINE = /[^\n]*/y, BLOCK = /\/\*[\s\S]*?(?:\*\/|$)/y, LONG_C = /--\[(=*)\[[\s\S]*?(?:\]\1\]|$)/y, LONG_S = /\[(=*)\[[\s\S]*?(?:\]\1\]|$)/y;
const CHAR = /'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^'\\\n])'/y, LIFETIME = /'[A-Za-z_]\w*/y;
const NUM = /(?:0x[\da-fA-F_]+|0b[01_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?)[A-Za-z]*\d*/y;
const WORD = /[A-Za-z_]\w*/y, WS = /\s+/y, OP = /[+\-*/%=<>!&|^~?:.,;@#$\\]+/y;

function classify(L, w, src, i, end, last) {
  if (L.kw.has(w)) return "keyword";
  if (L.lit.has(w)) return "boolean";
  if (last === L.fnKw) return "function";
  if (L.macro && src[end] === "!") return "function";
  if (L.ty.has(w)) return "type";
  if (/^[A-Z][A-Z0-9_]+$/.test(w)) return "constant";
  if (/^[A-Z]/.test(w)) return "type";
  let j = end; while (src[j] === " ") j++;
  if (src[j] === "(" || (L.macro && src.startsWith("::<", j))) return "function";
  if (src[i - 1] === ".") return "property";
  return "variable";
}

// → lines: [[text, category|null], …][]
export function tokenize(src, lang) {
  const L = LANG[lang], toks = [];
  if (!L) return split([[src, null]]);
  let i = 0, last = "";
  const at = re => { re.lastIndex = i; const m = re.exec(src); return m ? m[0] : null; };
  while (i < src.length) {
    const ch = src[i]; let m, c;
    if (L.long && (m = at(LONG_C))) c = "comment";
    else if (L.line && src.startsWith(L.line, i)) { m = at(LINE); c = "comment"; }
    else if (L.block && src.startsWith("/*", i)) { m = at(BLOCK); c = "comment"; }
    else if (L.long && (m = at(LONG_S))) c = "string";
    else if (L.str.includes(ch)) { m = at(STR[ch]); c = L.json && /^\s*:/.test(src.slice(i + m.length, i + m.length + 8)) ? "property" : "string"; }
    else if (L.char && (m = at(CHAR))) c = "string";
    else if (L.char && (m = at(LIFETIME))) c = "label";
    else if (L.attr && (m = at(L.attr))) c = "attribute";
    else if ((m = at(NUM))) c = "number";
    else if ((m = at(WORD))) c = classify(L, m, src, i, i + m.length, last);
    else if ((m = at(WS))) c = null;
    else if ((m = at(OP))) c = "operator";
    else { m = ch; c = "punctuation"; }
    toks.push([m, c]);
    if (c !== null) last = /^[A-Za-z_]\w*$/.test(m) ? m : "";
    i += m.length;
  }
  return split(toks);
}

function split(toks) {
  const lines = [[]];
  toks.forEach(([t, c]) => t.split("\n").forEach((p, k) => { if (k) lines.push([]); if (p) lines[lines.length - 1].push([p, c]); }));
  return lines;
}

const COL = { comment: "comment", string: "string", number: "literal", boolean: "literal", keyword: "keyword", function: "function", type: "type", constant: "type", attribute: "type", property: "symbol", label: "symbol", parameter: "symbol", operator: "operator", punctuation: "operator", variable: "variable" };
export const synColor = c => "var(--syn-" + (COL[c] || "variable") + ")";

export const KEYWORDS = Object.fromEntries(Object.entries(LANG).map(([k, L]) => [k, [...L.kw, ...L.lit]]));
export function identifiers(src, lang) {
  const L = LANG[lang], out = new Set();
  (src.match(/[A-Za-z_]\w{2,}/g) || []).forEach(w => { if (!L || (!L.kw.has(w) && !L.lit.has(w))) out.add(w); });
  return [...out];
}
