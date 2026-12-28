// CodeView's rows, marks and chunking, CodeEditor's rows, diagnostics, status strip and the
// fallback edit path: jsdom. The real textarea (execCommand, selection, scrolling) and the
// 100 000-line counts are in code.browser.test.tsx.

import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { afterEach, describe, expect, onTestFinished, test, vi } from "vitest";
import { CodeEditor, LARGE_CHARS, LARGE_LINES, OVERSCAN_ROWS } from "./CodeEditor.tsx";
import { CHUNK, CodeView, HIGHLIGHT_ALL, paintTokens } from "./CodeView.tsx";

afterEach(() => {
  vi.restoreAllMocks();
});

const lines = (n: number, f: (i: number) => string) => Array.from({ length: n }, (_, i) => f(i)).join("\n");

describe("CodeView", () => {
  test("numbers from `start`, washes marked and current rows, tints their numbers", () => {
    const r = render(() => (
      <CodeView code={"fn a() {}\nlet b = 1;\nlet c = 2;\n"} language="rust" start={10} marks={{ 11: "error" }} current={12} />
    ));
    const rows = r.container.querySelectorAll<HTMLElement>("[data-code-row]");
    // The trailing newline doesn't make an empty last row.
    expect(rows.length).toBe(3);
    expect(rows[0].firstElementChild?.textContent).toBe("10");
    expect(rows[1].style.background).toBe("var(--log-error-row)");
    expect((rows[1].firstElementChild as HTMLElement).style.color).toBe("var(--danger-text)");
    expect(rows[2].style.background).toBe("var(--code-line-current)");
    expect((rows[2].firstElementChild as HTMLElement).style.color).toBe("var(--code-number-current)");
    const fn = [...rows[0].querySelectorAll<HTMLElement>("span span")].find((s) => s.textContent === "fn");
    expect(fn?.style.color).toBe("var(--syn-keyword)");
  });

  test("without numbers a spacer holds the pad; wrap makes the text pre-wrap and the gutter scroll", () => {
    const r = render(() => <CodeView code="x" numbers={false} wrap />);
    const row = r.container.querySelector("[data-code-row]") as HTMLElement;
    expect((row.firstElementChild as HTMLElement).style.width).toBe("12px");
    expect((row.lastElementChild as HTMLElement).style.whiteSpace).toBe("pre-wrap");
    const g = render(() => <CodeView code="x" wrap />);
    const gut = g.container.querySelector("[data-code-row]")?.firstElementChild as HTMLElement;
    expect(gut.style.position).toBe("relative");
  });

  test("a new `code` repaints from the doc", () => {
    const [code, setCode] = createSignal("a\nb");
    const r = render(() => <CodeView code={code()} />);
    setCode("a\nbc\nd");
    const rows = r.container.querySelectorAll("[data-code-row]");
    expect([...rows].map((e) => e.lastElementChild?.textContent)).toEqual(["a", "bc", "d"]);
  });

  test(`past ${HIGHLIGHT_ALL} lines: chunks; with no layout only the first is highlighted, the rest are plain text`, () => {
    const n = 1000;
    const r = render(() => <CodeView code={lines(n, (i) => `v${i}`)} marks={{ 900: "warning" }} />);
    const chunks = r.container.querySelectorAll<HTMLElement>("[data-code-chunk]");
    expect(chunks.length).toBe(Math.ceil(n / CHUNK));
    expect(chunks[0].querySelectorAll("[data-code-row]").length).toBe(CHUNK);
    expect(chunks[1].querySelector("[data-code-row]")).toBeNull();
    const plain = chunks[1].querySelector("[data-code-plain]") as HTMLElement;
    expect(plain.firstElementChild?.textContent).toBe(lines(CHUNK, (i) => String(CHUNK + i + 1)));
    expect(plain.lastElementChild?.textContent).toBe(lines(CHUNK, (i) => `v${CHUNK + i}`));
    expect(chunks[1].style.contentVisibility).toBe("auto");
    // Line 900's chunk carries its mark, so it's highlighted.
    const marked = chunks[Math.floor(899 / CHUNK)];
    expect(marked.querySelector('[data-code-row="899"]')).not.toBeNull();
    // The listing is as wide as the longest line, since plain chunks may be skipped.
    expect((chunks[0].parentElement as HTMLElement).style.minWidth).toContain("ch");
  });

  test("wrapped plain chunks are a row per line, so the numbers stay with their lines", () => {
    const r = render(() => <CodeView code={lines(600, (i) => `w${i}`)} wrap />);
    const chunk = r.container.querySelector('[data-code-chunk="2"]') as HTMLElement;
    const rows = chunk.querySelectorAll("[data-code-plain]");
    expect(rows.length).toBe(CHUNK);
    expect(rows[0].textContent).toBe(`${2 * CHUNK + 1}w${2 * CHUNK}`);
  });

  test("paintTokens splits tokens at squiggle edges and underlines the inside", () => {
    const r = render(() => <div>{paintTokens([["abcdef", null], ["gh", "keyword"]], [{ a: 2, b: 7, severity: "warning" }])}</div>);
    const spans = [...(r.container.firstElementChild as HTMLElement).children] as HTMLElement[];
    expect(spans.map((s) => s.textContent)).toEqual(["ab", "cdef", "g", "h"]);
    expect(spans[0].style.textDecorationLine).toBe("");
    expect(spans[1].style.textDecorationStyle).toBe("wavy");
    expect(spans[1].style.textDecorationColor).toBe("var(--warn-meta)");
    expect(spans[2].style.textDecorationStyle).toBe("wavy");
    expect(spans[3].style.textDecorationLine).toBe("");
  });
});

describe("CodeEditor", () => {
  test("mounts a box's worth of rows, absolutely placed in a wrapper as tall as every line", () => {
    const r = render(() => <CodeEditor defaultValue={lines(5000, (i) => `x${i}`)} />);
    const rows = r.container.querySelectorAll<HTMLElement>("[data-code-row]");
    expect(rows.length).toBe(Math.ceil((600 - 6) / 18) + OVERSCAN_ROWS);
    expect(rows[3].style.top).toBe(`${6 + 3 * 18}px`);
    expect((rows[0].parentElement as HTMLElement).style.height).toBe(`${12 + 5000 * 18}px`);
  });

  test("placeholder on an empty doc; the status strip shows Ln/Col, indent and language; status={false} hides it", () => {
    const r = render(() => <CodeEditor placeholder="type here" language="wgsl" tabSize={2} />);
    expect(r.getByText("type here")).toBeTruthy();
    expect(r.getByText("Ln 1, Col 1")).toBeTruthy();
    expect(r.getByText("Spaces: 2")).toBeTruthy();
    expect(r.getByText("WGSL")).toBeTruthy();
    expect(r.getByLabelText("WGSL editor").tagName).toBe("TEXTAREA");
    const q = render(() => <CodeEditor status={false} />);
    expect(q.queryByText(/^Ln /)).toBeNull();
  });

  test("diagnostics: counts, a squiggle, a gutter dot and a washed row; hovering the gutter shows the message", () => {
    const r = render(() => (
      <CodeEditor
        defaultValue={"local a = 1\nprint(b)\n"}
        language="lua"
        diagnostics={[
          { line: 2, col: 7, message: "unknown global 'b'", code: "E1" },
          { line: 1, col: 7, severity: "warning", message: "unused" },
        ]}
      />
    ));
    expect(r.getByTitle("Next error").textContent).toBe("1");
    expect(r.getByTitle("Next warning").textContent).toBe("1");
    const row = r.container.querySelector('[data-code-row="1"]') as HTMLElement;
    expect(row.style.background).toBe("var(--log-error-row)");
    const b = [...row.querySelectorAll<HTMLElement>("span span")].find((s) => s.textContent === "b");
    expect(b?.style.textDecorationStyle).toBe("wavy");
    const gutter = row.firstElementChild as HTMLElement;
    expect((gutter.firstElementChild as HTMLElement).style.borderRadius).toBe("50%");
    fireEvent.mouseEnter(gutter);
    const tip = r.container.querySelector("[data-code-tip]") as HTMLElement;
    expect(tip.textContent).toBe("Error E1unknown global 'b'");
    fireEvent.mouseLeave(gutter);
    expect(r.container.querySelector("[data-code-tip]")).toBeNull();
  });

  test("without execCommand an edit goes through setRangeText and still reaches onChange", () => {
    const exec = vi.fn(() => false);
    const had = Object.getOwnPropertyDescriptor(document, "execCommand");
    Object.defineProperty(document, "execCommand", { value: exec, configurable: true });
    onTestFinished(() => {
      if (had) Object.defineProperty(document, "execCommand", had);
      else Reflect.deleteProperty(document, "execCommand");
    });
    const onChange = vi.fn();
    const r = render(() => <CodeEditor defaultValue="ab" onChange={onChange} />);
    const ta = r.container.querySelector("textarea") as HTMLTextAreaElement;
    ta.setSelectionRange(1, 1);
    fireEvent.keyDown(ta, { key: "Tab" });
    expect(exec).toHaveBeenCalledWith("insertText", false, "   ");
    expect(onChange).toHaveBeenLastCalledWith("a   b");
    expect(ta.value).toBe("a   b");
  });

  test("a controlled editor whose owner keeps its value shows the value, not the typed text", () => {
    const r = render(() => <CodeEditor value="fixed" />);
    const ta = r.container.querySelector("textarea") as HTMLTextAreaElement;
    ta.value = "fixedx";
    fireEvent.input(ta);
    expect(ta.value).toBe("fixed");
  });

  test("readOnly ignores the editing keys", () => {
    const onChange = vi.fn();
    const r = render(() => <CodeEditor defaultValue="ab" readOnly onChange={onChange} />);
    const ta = r.container.querySelector("textarea") as HTMLTextAreaElement;
    expect(ta.readOnly).toBe(true);
    const ev = new KeyboardEvent("keydown", { key: "Tab", cancelable: true, bubbles: true });
    ta.dispatchEvent(ev);
    expect(ev.defaultPrevented).toBe(false);
    expect(onChange).not.toHaveBeenCalled();
  });
});

describe("CodeEditor with a very large text", () => {
  const large = "x\n".repeat(LARGE_LINES);
  const question = (r: { container: HTMLElement }) => r.container.querySelector("[data-code-large]");
  const input = (r: { container: HTMLElement }) => r.container.querySelector("textarea");

  test("asks before opening it, says how large it is, and opens it at the top with the focus", () => {
    const r = render(() => <CodeEditor defaultValue={large} language="lua" />);
    expect(question(r)?.textContent).toContain("293 KB, 150,001 lines.");
    expect(input(r)).toBeNull();
    fireEvent.click(r.getByText("Open anyway"));
    expect(question(r)).toBeNull();
    expect(input(r)?.value).toBe(large);
    expect(document.activeElement).toBe(input(r));
    expect(input(r)?.selectionStart).toBe(0);
  });

  test("a text at the limits opens, one past either doesn't", () => {
    const opens = (text: string) => {
      const r = render(() => <CodeEditor value={text} />);
      const open = !!input(r);
      r.unmount();
      return open;
    };
    expect(opens("\n".repeat(LARGE_LINES - 1))).toBe(true);
    expect(opens("\n".repeat(LARGE_LINES))).toBe(false);
    expect(opens("x".repeat(LARGE_CHARS))).toBe(true);
    expect(opens("x".repeat(LARGE_CHARS + 1))).toBe(false);
  });

  test("asks when the owner swaps a large text in, and not for the small one that follows", () => {
    const [value, setValue] = createSignal("small");
    const r = render(() => <CodeEditor value={value()} onChange={setValue} />);
    const ta = input(r) as HTMLTextAreaElement;
    ta.value = "small!";
    fireEvent.input(ta);
    setValue(large);
    expect(input(r)).toBeNull();
    expect(question(r)).toBeTruthy();
    // The text last typed here, handed back.
    setValue("small!");
    expect(question(r)).toBeNull();
    expect(input(r)?.value).toBe("small!");
  });

  test("the answer holds while the text stays large, and is asked for again after a small one", () => {
    const [value, setValue] = createSignal(large);
    const r = render(() => <CodeEditor value={value()} onChange={setValue} />);
    fireEvent.click(r.getByText("Open anyway"));
    setValue(`-- reformatted\n${large}`);
    expect(input(r)).toBeTruthy();
    setValue("small");
    setValue(large);
    expect(question(r)).toBeTruthy();
  });

  test("a text that grows past the limit in the editor stays open", () => {
    const [value, setValue] = createSignal("small");
    const r = render(() => <CodeEditor value={value()} onChange={setValue} />);
    const ta = input(r) as HTMLTextAreaElement;
    ta.value = large;
    fireEvent.input(ta);
    expect(value()).toBe(large);
    expect(input(r)).toBe(ta);
  });
});
