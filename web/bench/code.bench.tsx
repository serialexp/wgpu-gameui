// CodeView and CodeEditor at 10 000 and 100 000 lines. CodeView keeps the whole text in the
// document (plain blocks under content-visibility, for selection and find-in-page), so its mount
// grows with the document. CodeEditor types into a textarea holding the whole document, as upstream
// does, so its mount and keystroke are measured next to a bare textarea's: the floor any component
// on that design pays (docs/design/forge-web.md, "Performance").

import { createSignal } from "solid-js";
import { beforeAll, test } from "vitest";
import { CodeEditor } from "../packages/forge-solid/src/code/CodeEditor.tsx";
import { CodeView } from "../packages/forge-solid/src/code/CodeView.tsx";
import { codeLines } from "../packages/forge-solid/src/scale.test-util.ts";
import { loadForge, type Mounted, measure, mount, scrollTo, settle } from "./harness.tsx";

beforeAll(loadForge);

const lua = (n: number) => codeLines(n, (i) => `local v${i} = ${i} -- line ${i}`);

/** Alternately type an "x" at the caret and delete it, so the document keeps its length. */
function keystroke(ta: HTMLTextAreaElement, at: number) {
  let typed = false;
  return () => {
    if (document.activeElement !== ta) ta.focus();
    if (!typed) ta.setSelectionRange(at, at);
    document.execCommand(typed ? "delete" : "insertText", false, typed ? undefined : "x");
    typed = !typed;
  };
}

const rust = (n: number) => codeLines(n, (i) => `let v${i} = ${i}; // ${i}`);

test("CodeView", async ({ bench }) => {
  for (const n of [10_000, 100_000]) {
    const text = rust(n);
    let m: Mounted | undefined;
    await measure(bench, `codeview.${n / 1000}k.mount.frame`, () => {
      m = mount(() => (
        <div style={{ width: "480px" }}>
          <CodeView code={text} language="rust" maxHeight={240} />
        </div>
      ));
    }, { afterEach: () => m?.dispose(), iterations: 10 });
  }
  const src = rust(100_000);
  const m = mount(() => (
    <div style={{ width: "480px" }}>
      <CodeView code={src} language="rust" maxHeight={240} />
    </div>
  ));
  await settle();
  const box = m.el.firstElementChild?.firstElementChild as HTMLElement;
  let flip = false;
  // A jump between the first and the middle chunk: chunks re-highlight near the view.
  await measure(bench, "codeview.100k.scroll.frame", () => {
    flip = !flip;
    scrollTo(box, flip ? box.scrollHeight / 2 : 0);
  });
  m.dispose();
});

for (const n of [10_000, 100_000]) {
  const k = `${n / 1000}k`;
  test(`CodeEditor at ${k} lines`, async ({ bench }) => {
    const src = lua(n);
    let m: Mounted | undefined;
    await measure(bench, `codeeditor.${k}.mount.frame`, () => {
      m = mount(() => (
        <div style={{ width: "520px" }}>
          <CodeEditor value={src} language="lua" height={240} />
        </div>
      ));
    }, { afterEach: () => m?.dispose(), iterations: 10 });

    const [value, setValue] = createSignal(src);
    m = mount(() => (
      <div style={{ width: "520px" }}>
        <CodeEditor value={value()} onChange={setValue} language="lua" height={240} />
      </div>
    ));
    await settle();
    const ta = m.el.querySelector("textarea") as HTMLTextAreaElement;
    const middle = n / 2;
    const box = ta.parentElement?.parentElement as HTMLElement;
    scrollTo(box, middle * 18);
    await settle();
    const at = src.indexOf(`local v${middle} `) + 6;
    ta.focus();
    ta.setSelectionRange(at, at);
    await settle();
    await measure(bench, `codeeditor.${k}.keystroke.frame`, keystroke(ta, at), { iterations: 30 });
    m.dispose();

    // The floor: a bare textarea holding the same text, in the editor's font and size.
    const bareUi = () => (
      <textarea
        value={src}
        spellcheck={false}
        style={{ width: "520px", height: "240px", "font-family": "var(--font-mono)", "font-size": "12px", "line-height": "18px", "white-space": "pre" }}
      />
    );
    let b: Mounted | undefined;
    await measure(bench, `textarea.${k}.mount.frame`, () => {
      b = mount(bareUi);
    }, { afterEach: () => b?.dispose(), iterations: 10 });
    const bare = mount(bareUi);
    const bt = bare.el.querySelector("textarea") as HTMLTextAreaElement;
    bt.focus();
    bt.setSelectionRange(at, at);
    await settle();
    await measure(bench, `textarea.${k}.keystroke.frame`, keystroke(bt, at), { iterations: 30 });
    bare.dispose();
  });
}
