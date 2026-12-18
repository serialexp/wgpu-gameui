// CodeEditor's keys on a real textarea (execCommand, selection), and both components' work at
// 100 000 lines: rows mounted, chunks highlighted, and what one keystroke touches. Chromium.

import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { afterEach, describe, expect, test, vi } from "vitest";
import { CodeEditor, OVERSCAN_ROWS } from "./CodeEditor.tsx";
import { CHUNK, CodeView } from "./CodeView.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

const until = (check: () => boolean) => vi.waitFor(() => expect(check()).toBe(true), { timeout: 5000, interval: 20 });
const frame = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));

function editor(initial: string, extra: Record<string, unknown> = {}) {
  cleanup?.();
  const [value, setValue] = createSignal(initial);
  const result = render(() => (
    <div style={{ width: "520px" }}>
      <CodeEditor value={value()} onChange={setValue} language="lua" height={240} {...extra} />
    </div>
  ));
  cleanup = result.unmount;
  const ta = result.container.querySelector("textarea") as HTMLTextAreaElement;
  // Select, then focus: focusing scrolls the caret into view, and a fresh textarea's is at the end.
  const caret = (p: number, e = p) => {
    ta.setSelectionRange(p, e);
    ta.focus();
    fireEvent.select(ta);
  };
  const type = (text: string) => {
    ta.focus();
    document.execCommand("insertText", false, text);
  };
  return { result, ta, value, caret, type };
}

const lines = (n: number, f: (i: number) => string) => Array.from({ length: n }, (_, i) => f(i)).join("\n");

describe("CodeEditor keys", () => {
  test("brackets auto-close, typing the closer steps over it, Backspace eats the pair", () => {
    const { ta, value, caret } = editor("x = ");
    caret(4);
    fireEvent.keyDown(ta, { key: "(" });
    expect(value()).toBe("x = ()");
    expect(ta.selectionStart).toBe(5);
    fireEvent.keyDown(ta, { key: ")" });
    expect(value()).toBe("x = ()");
    expect(ta.selectionStart).toBe(6);
    caret(5);
    fireEvent.keyDown(ta, { key: "Backspace" });
    expect(value()).toBe("x = ");
  });

  test("a quote after a word char doesn't auto-close; a selection gets wrapped", () => {
    const { ta, value, caret } = editor("ab cd");
    caret(2);
    fireEvent.keyDown(ta, { key: '"' });
    expect(value()).toBe("ab cd");
    caret(3, 5);
    fireEvent.keyDown(ta, { key: "[" });
    expect(value()).toBe("ab [cd]");
    expect([ta.selectionStart, ta.selectionEnd]).toEqual([4, 6]);
  });

  test("Enter keeps the indent and steps in after `then`; between braces it opens a block", () => {
    const { ta, value, caret } = editor("  if x then");
    caret(11);
    fireEvent.keyDown(ta, { key: "Enter" });
    expect(value()).toBe("  if x then\n      ");
    const b = editor("t = {}");
    b.caret(5);
    fireEvent.keyDown(b.ta, { key: "Enter" });
    expect(b.value()).toBe("t = {\n    \n}");
    expect(b.ta.selectionStart).toBe(10);
  });

  test("Tab indents to the next stop, Shift-Tab outdents, Tab on lines indents them all, Backspace eats a step", () => {
    const { ta, value, caret } = editor("ab\ncd");
    caret(1);
    fireEvent.keyDown(ta, { key: "Tab" });
    expect(value()).toBe("a   b\ncd");
    caret(0, 7);
    fireEvent.keyDown(ta, { key: "Tab" });
    expect(value()).toBe("    a   b\n    cd");
    caret(12);
    fireEvent.keyDown(ta, { key: "Tab", shiftKey: true });
    expect(value()).toBe("    a   b\ncd");
    caret(4);
    fireEvent.keyDown(ta, { key: "Backspace" });
    expect(value()).toBe("a   b\ncd");
  });

  test("typing a word opens completion (items, keywords, identifiers); Enter accepts a function with ()", async () => {
    const { result, ta, value, caret, type } = editor("local spawner = 1\n", {
      completions: [{ label: "spawn", kind: "function", detail: "(kind)" }],
    });
    caret(value().length);
    type("sp");
    await until(() => !!result.container.querySelector("[data-code-completion]"));
    const items = [...result.container.querySelectorAll("[data-code-completion]")].map((e) =>
      e.getAttribute("data-code-completion"),
    );
    expect(items).toEqual(["spawn", "spawner"]);
    fireEvent.keyDown(ta, { key: "Enter" });
    expect(value()).toBe("local spawner = 1\nspawn()");
    expect(ta.selectionStart).toBe(value().length - 1);
    expect(result.container.querySelector("[data-code-completion]")).toBeNull();
    // Ctrl-Space with no word before the caret offers everything.
    fireEvent.keyDown(ta, { key: " ", ctrlKey: true });
    await until(() => !!result.container.querySelector("[data-code-completion]"));
    fireEvent.keyDown(ta, { key: "Escape" });
    await until(() => !result.container.querySelector("[data-code-completion]"));
  });

  test("the status strip follows the caret and jumps to the next error", async () => {
    const { result, ta, caret } = editor("a\nbb\nccc\n", {
      diagnostics: [
        { line: 3, col: 2, message: "bad" },
        { line: 2, col: 1, severity: "warning", message: "meh" },
      ],
    });
    const pos = result.container.querySelector("[data-code-caret]") as HTMLElement;
    caret(3);
    await until(() => pos.textContent === "Ln 2, Col 2");
    fireEvent.click(result.getByTitle("Next error"));
    expect(ta.selectionStart).toBe(6);
    await until(() => pos.textContent === "Ln 3, Col 2");
    expect(result.getByTitle("Next warning").textContent).toBe("1");
  });
});

describe("CodeEditor hover", () => {
  test("the pointer over a squiggle shows its message; off it the tip goes", async () => {
    const { result, ta } = editor("local a = 1\nprint(plyer)\n", {
      diagnostics: [{ line: 2, col: 7, message: "unknown global 'plyer'" }],
    });
    const word = [...result.container.querySelectorAll<HTMLElement>('[data-code-row="1"] span span')].find(
      (s) => s.textContent === "plyer",
    ) as HTMLElement;
    const r = word.getBoundingClientRect();
    fireEvent.mouseMove(ta, { clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 });
    await until(() => result.container.querySelector("[data-code-tip]")?.textContent === "Errorunknown global 'plyer'");
    fireEvent.mouseMove(ta, { clientX: r.right + 40, clientY: r.top + r.height / 2 });
    await until(() => !result.container.querySelector("[data-code-tip]"));
  });

  test("after the body text size changes (a theme switch), hover still finds the squiggle", async () => {
    const { result, ta } = editor("print(a, plyer)\n", {
      diagnostics: [{ line: 1, col: 10, message: "unknown global 'plyer'" }],
    });
    (result.container.firstElementChild as HTMLElement).style.setProperty("--text-body", "20px");
    await frame();
    await frame();
    const word = [...result.container.querySelectorAll<HTMLElement>('[data-code-row="0"] span span')].find(
      (s) => s.textContent === "plyer",
    ) as HTMLElement;
    const r = word.getBoundingClientRect();
    fireEvent.mouseMove(ta, { clientX: r.right - 3, clientY: r.top + r.height / 2 });
    await until(() => !!result.container.querySelector("[data-code-tip]"));
  });
});

describe("CodeEditor at 100 000 lines", () => {
  test("mounts only the shown rows, and a keystroke repaints only its row", async () => {
    const src = lines(100_000, (i) => `local v${i} = ${i} -- line ${i}`);
    const { result, ta, caret, value } = editor(src);
    const rows = () => result.container.querySelectorAll("[data-code-row]");
    const shown = Math.ceil(240 / 18) + 2 * OVERSCAN_ROWS + 1;
    expect(rows().length).toBeLessThanOrEqual(shown);
    expect(rows().length).toBeGreaterThan(10);

    // Scroll to the middle: the rows there mount, and only about a box's worth.
    const box = ta.parentElement?.parentElement as HTMLElement;
    box.scrollTop = 50_000 * 18;
    fireEvent.scroll(box);
    await until(() => !!result.container.querySelector('[data-code-row="50000"]'));
    expect(rows().length).toBeLessThanOrEqual(shown);
    const row = result.container.querySelector('[data-code-row="50000"]') as HTMLElement;
    expect(row.textContent).toBe("50001local v50000 = 50000 -- line 50000");

    // Type into line 50 000: only that row's text changes.
    const at = src.indexOf("local v50000 ") + 6;
    caret(at);
    await frame();
    const changed = new Set<Element>();
    const watch = new MutationObserver((records) => {
      for (const r of records) {
        const el = r.target instanceof Element ? r.target : r.target.parentElement;
        const owner = el?.closest("[data-code-row]");
        if (owner) changed.add(owner);
      }
    });
    watch.observe(result.container, { subtree: true, childList: true, characterData: true, attributes: true });
    document.execCommand("insertText", false, "x");
    await frame();
    watch.disconnect();
    expect(value().length).toBe(src.length + 1);
    expect([...changed].map((e) => e.getAttribute("data-code-row"))).toEqual(["50000"]);
    expect(row.textContent).toBe("50001local xv50000 = 50000 -- line 50000");
  });
});

describe("CodeView at 100 000 lines", () => {
  test("highlights only the chunks near the view, keeps all the text, and follows the scroll", async () => {
    const src = lines(100_000, (i) => `let v${i} = ${i}; // ${i}`);
    const result = render(() => (
      <div style={{ width: "480px" }}>
        <CodeView code={src} language="rust" maxHeight={240} />
      </div>
    ));
    cleanup = result.unmount;
    const box = result.container.firstElementChild?.firstElementChild as HTMLElement;
    const rows = () => result.container.querySelectorAll("[data-code-row]").length;
    // Near the top: a chunk or two in the box and its 600px margin.
    await until(() => rows() > 0);
    expect(rows()).toBeLessThanOrEqual(CHUNK * 2);
    expect(result.container.querySelectorAll("[data-code-chunk]").length).toBe(Math.ceil(100_000 / CHUNK));
    // Every line is in the document (selection, copy, find-in-page), highlighted or not.
    expect(box.textContent?.includes("let v99999 = 99999; // 99999")).toBe(true);

    box.scrollTop = box.scrollHeight / 2;
    await until(() => !!result.container.querySelector('[data-code-row="50000"]'));
    await frame();
    expect(rows()).toBeLessThanOrEqual(CHUNK * 3);
    const spans = result.container.querySelector('[data-code-row="50000"]')?.querySelectorAll("span span");
    expect(spans?.length).toBeGreaterThan(3);
    // The rows near the top went back to plain text.
    expect(result.container.querySelector('[data-code-row="0"]')).toBeNull();
  });

  test("a selection in a plain chunk keeps it highlighted; a marked line's chunk is always highlighted", async () => {
    const src = lines(10_000, (i) => `x${i}`);
    const result = render(() => <CodeView code={src} marks={{ 9001: "error" }} maxHeight={200} />);
    cleanup = result.unmount;
    const chunkOf = (line: number) => Math.floor((line - 1) / CHUNK);
    await until(() => !!result.container.querySelector('[data-code-row="9000"]'));
    const far = result.container.querySelector(`[data-code-chunk="${chunkOf(5000)}"]`) as HTMLElement;
    expect(far.querySelector("[data-code-row]")).toBeNull();
    const text = far.querySelector("[data-code-plain] span:last-child")?.firstChild as Text;
    document.getSelection()?.setBaseAndExtent(text, 0, text, 3);
    await until(() => !!far.querySelector("[data-code-row]"));
    document.getSelection()?.removeAllRanges();
    await until(() => !far.querySelector("[data-code-row]"));
  });
});
