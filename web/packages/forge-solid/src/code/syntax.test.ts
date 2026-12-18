// The line scanner against upstream's whole-source scanner (kept as written, as the oracle):
// every line's tokens must match, on fixtures with every multi-line construct and on
// generated sources.

import { describe, expect, test } from "vitest";
import { identifiers, LINE_START, type LineState, lineWords, type SyntaxToken, tokenize, tokenizeLine } from "./syntax.ts";

/** Tokenize `src` a line at a time, carrying the state, as CodeDoc does. */
function byLines(src: string, lang: string): SyntaxToken[][] {
  const out: SyntaxToken[][] = [];
  let st: LineState = LINE_START;
  let at = 0;
  for (const line of src.split("\n")) {
    const r = tokenizeLine(src, at, line, lang, st);
    out.push(r.toks);
    st = r.end;
    at += line.length + 1;
  }
  return out;
}

const FIXTURES: Record<string, string[]> = {
  rust: [
    "fn main() {\n    let x = 5; // five\n    println!(\"{}\", x);\n}",
    "/* a\n block\n comment */ fn\n  spaced() {}",
    "/* never closed\n fn x() {}",
    "#[derive(Debug)]\nstruct A<'a> { r: &'a str, c: char }\nconst C: char = '\\n'; let q = '\\u{1F600}';",
    "let s = \"unterminated\nnext line\";\nimpl Foo for Bar { fn go(&self) -> Vec::<u8> { vec![] } }",
    "0x1F_u8 + 1.5e-3f32 + 0b1010 + 3usize",
    "",
    "\n\n",
    "a.b.c(d).E_CONST\n.method()",
  ],
  lua: [
    "local function f(a, b)\n  return a .. b -- join\nend",
    "--[[ long\ncomment ]] x = 1\n--[==[ level\n]] still\n]==] y = [[\nstring\n]] z",
    "s = [=[ never closed\nlines\n",
    "--[ not long\nprint('hi', \"there\")",
    "t = { a = nil, b = true }\nfor i = 1, 10 do end",
  ],
  js: [
    "const t = `multi\nline ${x}\nend`;\nfunction go() { return 1; }",
    "let s = `ends with backslash \\\nand goes on`;",
    "let s = `unclosed\nto the end",
    "x = `tail\\",
    "`\\",
    "/* c */ class A extends B {}\n// line\nnew Map()",
    "a = 'one' + \"two\" + `three`",
  ],
  ts: ["interface A { x: number }\nconst a: A = { x: 1 };"],
  wgsl: [
    "@group(0) @binding(1) var<uniform> u: Uniforms;\n@compute @workgroup_size(64)\nfn main(@builtin(global_invocation_id) id: vec3<u32>) {\n  /* c\n */ let v = vec4f(1.0);\n}",
  ],
  json: [
    '{\n  "name": "forge",\n  "list": [1, 2.5, true, null],\n  "nested": {"k"\n  : "v"}\n}',
    '{"a"\n\n:1}',
    '["x",\n "y"]',
  ],
  plain: ["just text\nwith lines"],
};

describe("tokenizeLine matches tokenize line by line", () => {
  for (const [lang, srcs] of Object.entries(FIXTURES)) {
    test(lang, () => {
      for (const src of srcs) expect(byLines(src, lang)).toEqual(tokenize(src, lang));
    });
  }
});

/** A small deterministic PRNG (mulberry32), so a failure reproduces. */
function rng(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const PIECES = [
  "\n", "\n", " ", "  ", "\t", "fn ", "let ", "function ", "end", "local ", "x", "Foo", "CONST_A", "(", ")", "{", "}",
  "[", "]", "[[", "]]", "[=[", "]=]", "--", "--[[", "--[==[", "]==]", "//", "/*", "*/", '"', "'", "`", "\\", "\\\n",
  "${", "1", "0x1f", "2.5e3", "'a'", "'a", "#[x]", "@attr", "!", "::<", ".", ":", ",", ";", "=", "true", "null", "é",
];

describe("tokenizeLine matches tokenize on generated sources", () => {
  for (const lang of ["rust", "lua", "js", "wgsl", "json", "plain"]) {
    test(lang, () => {
      const r = rng(lang.length * 7919);
      for (let n = 0; n < 400; n++) {
        let src = "";
        const len = 1 + Math.floor(r() * 40);
        for (let k = 0; k < len; k++) src += PIECES[Math.floor(r() * PIECES.length)];
        const want = tokenize(src, lang);
        const got = byLines(src, lang);
        if (JSON.stringify(got) !== JSON.stringify(want)) expect({ src, got }).toEqual({ src, got: want });
      }
    });
  }
});

describe("lineWords", () => {
  test("is identifiers() split by line, with repeats", () => {
    const src = "let alpha = beta;\nfn gamma(alpha) {}\nnil and xyz";
    const flat = src.split("\n").flatMap((l) => lineWords(l, "rust"));
    expect([...new Set(flat)]).toEqual(identifiers(src, "rust"));
    expect(lineWords("local foo = nil and bar", "lua")).toEqual(["foo", "bar"]);
  });
});
