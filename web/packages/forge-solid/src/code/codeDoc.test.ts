// CodeDoc: after any edit its lines, offsets and tokens equal a fresh whole-source scan, and
// an edit costs work in proportion to what it touched (counted, not timed).

import { describe, expect, test } from "vitest";
import { CodeDoc, commonPrefix, commonSuffix, displayCols, EAGER_LINES, LONG_LINE } from "./codeDoc.ts";
import { identifiers, tokenize } from "./syntax.ts";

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

/** The doc agrees with a whole-source scan of its text. */
function expectFresh(doc: CodeDoc): void {
  const lines = doc.text.split("\n");
  expect(doc.lines).toEqual(lines);
  let at = 0;
  const starts = lines.map((l) => {
    const s = at;
    at += l.length + 1;
    return s;
  });
  expect(doc.starts).toEqual(starts);
  const want = tokenize(doc.text, doc.lang);
  for (let i = 0; i < doc.count; i++) expect(doc.tokens(i)).toEqual(want[i]);
  expect(doc.maxCols).toBe(Math.max(...lines.map((l) => displayCols(l, 4))));
}

const RUST = [
  "/// Doc comment",
  "#[derive(Clone)]",
  "pub struct Thing<'a> { name: &'a str, count: u32 }",
  "",
  "impl<'a> Thing<'a> {",
  "    pub fn new(name: &'a str) -> Self {",
  '        Self { name, count: 0 } // "start"',
  "    }",
  "    /* bump",
  "       it */ fn bump(&mut self) { self.count += 1; }",
  "}",
];

const SNIPPETS = ["/*", "*/", '"', "\n", "\n\n", "fn ", "x", "  ", "{", "}", "// c", "'a", "\\", "`", "--[[", "]]", "\t"];

describe("CodeDoc.update", () => {
  test("random edits keep lines, offsets, widths and tokens equal to a fresh scan", () => {
    for (const lang of ["rust", "lua", "js", "json"]) {
      const r = rng(lang.length * 31);
      const doc = new CodeDoc(RUST.join("\n"), lang);
      for (let n = 0; n < 150; n++) {
        const t = doc.text;
        const a = Math.floor(r() * (t.length + 1));
        const b = Math.min(t.length, a + Math.floor(r() * 6));
        const ins = r() < 0.6 ? SNIPPETS[Math.floor(r() * SNIPPETS.length)] : "";
        // Read some tokens first, so the frontier sits somewhere in the document.
        doc.tokens(Math.floor(r() * doc.count));
        doc.update(t.slice(0, a) + ins + t.slice(b));
        expectFresh(doc);
      }
    }
  });

  test("identical text changes nothing; replacing everything still agrees", () => {
    const doc = new CodeDoc("a\nb", "rust");
    expect(doc.update("a\nb")).toBeNull();
    doc.update("");
    expectFresh(doc);
    doc.update("fn x() {}\n\n");
    expectFresh(doc);
  });

  test("lineOf and the changed span", () => {
    const doc = new CodeDoc("ab\ncd\nef", "plain");
    expect([0, 2, 3, 5, 6, 8, 99].map((p) => doc.lineOf(p))).toEqual([0, 0, 1, 1, 2, 2, 2]);
    expect(doc.update("ab\ncXd\nef")).toEqual({ from: 1, oldEnd: 2, newEnd: 2 });
    expect(doc.update("ab\ncX\nd\nef")).toEqual({ from: 1, oldEnd: 2, newEnd: 3 });
    expect(doc.update("ab\ncXd\nef")).toEqual({ from: 1, oldEnd: 3, newEnd: 2 });
    expect(commonPrefix("abcdef", "abcxef")).toBe(3);
    expect(commonSuffix("abcdef", "abcxef", 3)).toBe(2);
    const long = "x".repeat(10_000);
    expect(commonPrefix(`${long}a${long}`, `${long}b${long}`)).toBe(10_000);
    expect(commonSuffix(`${long}a${long}`, `${long}b${long}`, 10_000)).toBe(10_000);
  });

  test("tabs widen a line by their stops", () => {
    expect(displayCols("a\tb", 4)).toBe(5);
    expect(displayCols("\t\tx", 2)).toBe(5);
    const doc = new CodeDoc("x\n\t\ty", "plain");
    expect(doc.maxCols).toBe(9);
    doc.setTabSize(2);
    expect(doc.maxCols).toBe(5);
  });
});

/** A Rust-ish source of `n` lines. */
function bigSource(n: number): string {
  const out: string[] = [];
  for (let i = 0; i < n; i++) out.push(RUST[i % RUST.length].replace("Thing", `Thing${i % 97}`));
  return out.join("\n");
}

describe("CodeDoc at scale (counts, not durations)", () => {
  test("100 000 lines: a keystroke mid-document re-tokenizes and splits a line or two", () => {
    const doc = new CodeDoc(bigSource(100_000), "rust");
    expect(doc.stats.linesTokenized).toBe(0);
    // Reading the middle scans down to it once.
    doc.tokens(50_000);
    expect(doc.stats.linesTokenized).toBe(50_001);
    let text = doc.text;
    const at = doc.starts[50_000] + 4;
    const before = { ...doc.stats };
    for (let k = 0; k < 50; k++) {
      text = `${text.slice(0, at + k)}q${text.slice(at + k)}`;
      doc.update(text);
      doc.tokens(50_000);
    }
    expect(doc.stats.linesTokenized - before.linesTokenized).toBeLessThanOrEqual(50 * 2);
    expect(doc.stats.linesSplit - before.linesSplit).toBe(50);
    expect(doc.frontier).toBe(50_001);
    // A newline splits one line into two: still a couple of lines' work.
    const b2 = doc.stats.linesTokenized;
    text = `${text.slice(0, at)}\n${text.slice(at)}`;
    doc.update(text);
    expect(doc.count).toBe(100_001);
    expect(doc.stats.linesTokenized - b2).toBeLessThanOrEqual(3);
    expect(doc.lines[50_000]).toBe(text.slice(doc.starts[50_000], doc.starts[50_001] - 1));
  });

  test("opening a long comment at the top re-tokenizes at most EAGER_LINES, the rest when read", () => {
    // Lua, so nothing below closes it (the Rust lines hold a `*/`).
    const doc = new CodeDoc(bigSource(20_000), "lua");
    doc.tokens(19_999);
    const before = doc.stats.linesTokenized;
    doc.update(`--[[${doc.text}`);
    expect(doc.stats.linesTokenized - before).toBe(EAGER_LINES);
    expect(doc.frontier).toBe(EAGER_LINES);
    const line = doc.lines[15_000];
    expect(doc.tokens(15_000)).toEqual(line ? [[line, "comment"]] : []);
  });

  test("an append re-tokenizes only the new lines (a growing log)", () => {
    let text = bigSource(10_000);
    const doc = new CodeDoc(text, "rust");
    doc.tokens(9_999);
    const before = doc.stats.linesTokenized;
    for (let k = 0; k < 20; k++) {
      text += `\nlet line_${k} = ${k};`;
      doc.update(text);
      doc.tokens(doc.count - 1);
    }
    expect(doc.stats.linesTokenized - before).toBeLessThanOrEqual(20 * 2);
  });
});

describe("CodeDoc.identifiersFrom", () => {
  /** Upstream's order: identifiers() of the whole text, filtered. */
  function upstream(text: string, lang: string, pre: string, skip: Set<string>, limit: number): string[] {
    const lo = pre.toLowerCase();
    return identifiers(text, lang)
      .filter((w) => !skip.has(w) && w !== pre && w.toLowerCase().startsWith(lo))
      .slice(0, limit);
  }

  test("matches upstream's first-occurrence order through edits", () => {
    const r = rng(99);
    const doc = new CodeDoc(bigSource(300), "rust");
    const skip = new Set(["Thing1"]);
    for (let n = 0; n < 120; n++) {
      const t = doc.text;
      const a = Math.floor(r() * (t.length + 1));
      const ins = ["count", "Thing", "name_x", "\n", "zeta ", "Ab"][Math.floor(r() * 6)];
      const cut = Math.min(t.length, a + Math.floor(r() * 8));
      doc.update(t.slice(0, a) + ins + t.slice(cut));
      for (const pre of ["", "t", "Th", "TH", "na", "nA", "co", "zet", "Thing1"]) {
        expect(doc.identifiersFrom(pre, 8, skip)).toEqual(upstream(doc.text, "rust", pre, skip, 8));
      }
    }
  });

  test("100 000 lines: the index is built once; a suggestion after an edit scans little", () => {
    const doc = new CodeDoc(bigSource(100_000), "rust");
    doc.identifiersFrom("Th", 8, new Set());
    expect(doc.stats.linesIndexed).toBe(100_000);
    let text = doc.text;
    const at = doc.starts[60_000];
    for (let k = 0; k < 20; k++) {
      text = `${text.slice(0, at)}c${text.slice(at)}`;
      doc.update(text);
      expect(doc.identifiersFrom("co", 8, new Set()).length).toBeGreaterThan(0);
    }
    // Each edit re-indexes its one line.
    expect(doc.stats.linesIndexed).toBe(100_000 + 20);
  });
});

describe("CodeDoc token identity", () => {
  test("an edit keeps the token arrays of every line it didn't change, so views skip them", () => {
    const text = Array.from({ length: 200 }, (_, i) => `let v${i} = ${i}; /* ${i} */`).join("\n");
    const doc = new CodeDoc(text, "rust");
    const before = Array.from({ length: doc.count }, (_, i) => doc.tokens(i));
    // Insert in line 100, near its start: the scan restarts on line 99 (the look-behind).
    const at = doc.starts[100] + 2;
    doc.update(`${text.slice(0, at)}x${text.slice(at)}`);
    for (let i = 0; i < doc.count; i++) {
      if (i === 100) expect(doc.tokens(i)).not.toBe(before[i]);
      else expect(doc.tokens(i)).toBe(before[i]);
    }
    expectFresh(doc);
  });
});

test("a line past LONG_LINE is plain text in pieces, and what it opens still colours the lines after it", () => {
  // A two-unit character lies across the first cut.
  const long = `${"let a;".padEnd(LONG_LINE - 1)}😀${"x + ".repeat(LONG_LINE)} /* open`;
  const doc = new CodeDoc(`${long}\nstill a comment */ let b`, "rust");
  const pieces = doc.tokens(0);
  expect(pieces.map(([t]) => t).join("")).toBe(long);
  expect(pieces.every(([t, c]) => c === null && t.length <= LONG_LINE + 1 && !/^[\udc00-\udfff]/.test(t))).toBe(true);
  expect(pieces.length).toBe(Math.ceil(long.length / LONG_LINE));
  expect(doc.tokens(1)[0]).toEqual(["still a comment */", "comment"]);
  // Cut back to an ordinary length, it is highlighted again.
  doc.update("let a = 1; /* open\nstill a comment */ let b");
  expect(doc.tokens(0)[0]).toEqual(["let", "keyword"]);
});
