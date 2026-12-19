// ProgressDialog's log in Chromium: written in blocks that are laid out only in view, it opens at
// its tail, follows a burst of appended lines there, and stays put when scrolled away. Every
// assertion is a position or a count, never a duration (docs/design/forge-web.md, "Performance").

import { render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { afterEach, describe, expect, test } from "vitest";
import { LOG_BLOCK, ProgressDialog } from "./ProgressDialog.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

const frame = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));

describe("ProgressDialog's log at 10 000 lines", () => {
  test("opens at the tail, follows appends there, and stays put when scrolled away", async () => {
    const base = Array.from({ length: 10_000 }, (_, i) => `line ${i}`);
    const [log, setLog] = createSignal(base);
    const r = render(() => (
      <div style={{ position: "relative", width: "600px", height: "500px" }}>
        <ProgressDialog title="Build" log={log()} defaultLogOpen inline autoFocus={false} />
      </div>
    ));
    cleanup = r.unmount;
    const pre = r.container.querySelector("pre") as HTMLPreElement;
    const blocks = () => [...pre.children] as HTMLElement[];
    const atTail = () => pre.scrollHeight - pre.scrollTop - pre.clientHeight < 2;
    await frame();
    expect(blocks()).toHaveLength(10_000 / LOG_BLOCK);
    expect(getComputedStyle(blocks()[0]).contentVisibility).toBe("auto");
    expect(atTail()).toBe(true);
    // The last block is the one in view.
    const last = blocks()[blocks().length - 1].getBoundingClientRect();
    const box = pre.getBoundingClientRect();
    expect(last.bottom).toBeGreaterThan(box.top);
    expect(last.top).toBeLessThan(box.bottom);

    let next = base;
    for (let i = 0; i < 100; i++) {
      next = next.concat([`more ${i}`]);
      setLog(next);
    }
    await frame();
    expect(atTail()).toBe(true);
    expect(blocks()[blocks().length - 1].textContent).toBe("more 99");

    pre.scrollTop = 0;
    pre.dispatchEvent(new Event("scroll"));
    setLog(next.concat(["later"]));
    await frame();
    expect(pre.scrollTop).toBe(0);
  });
});
