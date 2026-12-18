// The Chrome and Windows groups in Chromium, where lists scroll, menus measure and windows drag.
// Every assertion is a count or a position, never a duration (docs/design/forge-web.md, "Performance").

import { render } from "@solidjs/testing-library";
import { createSignal, type JSX } from "solid-js";
import { afterEach, beforeAll, describe, expect, test } from "vitest";
import forgeEntry from "../../styles/forge.css?url";
import { FloatingWindow } from "../windows/FloatingWindow.tsx";
import { CONSOLE_ROW, Console, type ConsoleLine } from "./Console.tsx";
import { ContextMenu } from "./ContextMenu.tsx";
import { type RailEdge, ToolRail } from "./ToolRail.tsx";
import { UNDO_ROW, UndoHistory, type UndoStep } from "./UndoHistory.tsx";

beforeAll(async () => {
  const link = document.createElement("link");
  link.rel = "stylesheet";
  link.href = forgeEntry;
  const loaded = new Promise((resolve, reject) => {
    link.onload = resolve;
    link.onerror = reject;
  });
  document.head.append(link);
  await loaded;
});

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

const N = 10_000;
const VIEW = 300;
/** Rows a window of VIEW px plus 240 px of overscan each side can mount, with one partial row each end. */
const bound = (rowH: number) => Math.ceil((VIEW + 2 * 240) / rowH) + 2;

function mount(ui: () => JSX.Element) {
  const result = render(ui);
  cleanup = result.unmount;
  return result;
}

/** A positioned stage, as an app viewport would give a menu or a window. */
function Stage(props: { children: JSX.Element; w: number; h: number }) {
  return (
    <div style={{ position: "relative", width: `${props.w}px`, height: `${props.h}px`, overflow: "hidden" }}>
      {props.children}
    </div>
  );
}

const line = (i: number): ConsoleLine => ({ t: "12:00:00", level: "info", msg: `line ${i}` });
const mouse = (target: EventTarget, type: string, x: number, y: number) =>
  target.dispatchEvent(new MouseEvent(type, { bubbles: true, button: 0, clientX: x, clientY: y }));

describe("Console", () => {
  test("10 000 lines mount a window at the tail; scrolling away stops following and counts new lines", async () => {
    const [lines, setLines] = createSignal(Array.from({ length: N }, (_, i) => line(i)));
    const r = mount(() => <Console lines={lines()} height={VIEW + 30} />);
    const log = r.getByRole("log");
    const mounted = () => log.querySelectorAll(`div[style*="height: ${CONSOLE_ROW}px"]`).length;
    await expect.poll(() => r.queryByText(`line ${N - 1}`)).not.toBeNull();
    expect(mounted()).toBeLessThanOrEqual(bound(CONSOLE_ROW));
    expect(r.queryByText("line 0")).toBeNull();

    log.scrollTop = 0;
    log.dispatchEvent(new Event("scroll"));
    await expect.poll(() => r.queryByText("line 0")).not.toBeNull();
    await expect.poll(() => r.queryByText("↓ latest")).not.toBeNull();
    expect(mounted()).toBeLessThanOrEqual(bound(CONSOLE_ROW));

    setLines((l) => [...l, line(N), line(N + 1)]);
    await expect.poll(() => r.queryByText("↓ 2 new")).not.toBeNull();
    expect(log.scrollTop).toBe(0);

    r.getByText("↓ 2 new").click();
    await expect.poll(() => r.queryByText(`line ${N + 1}`)).not.toBeNull();
    await expect.poll(() => r.queryByText(/↓/)).toBeNull();
    expect(mounted()).toBeLessThanOrEqual(bound(CONSOLE_ROW));
  });
});

describe("UndoHistory", () => {
  test("End over 10 000 steps scrolls the current row into view, mounting only a window", async () => {
    const steps: UndoStep[] = Array.from({ length: N }, (_, i) => ({ id: `s${i}`, label: `Step ${i}` }));
    const [index, setIndex] = createSignal(0);
    const r = mount(() => <UndoHistory steps={steps} index={index()} onJump={setIndex} height={VIEW} />);
    const list = r.getByRole("listbox");
    list.focus();
    list.dispatchEvent(new KeyboardEvent("keydown", { key: "End", bubbles: true }));
    expect(index()).toBe(N);
    await expect.poll(() => r.container.querySelector(`[data-uh="${N}"]`)).not.toBeNull();
    const row = (r.container.querySelector(`[data-uh="${N}"]`) as HTMLElement).getBoundingClientRect();
    const box = list.getBoundingClientRect();
    expect(row.bottom).toBeLessThanOrEqual(box.bottom);
    expect(row.top).toBeGreaterThanOrEqual(box.top);
    expect(r.getAllByRole("option").length).toBeLessThanOrEqual(bound(UNDO_ROW));
    expect(list.getAttribute("aria-activedescendant")).toBe(r.container.querySelector(`[data-uh="${N}"]`)?.id);
  });
});

describe("ContextMenu", () => {
  const items = [{ label: "Cut" }, { label: "Copy" }, { label: "Paste" }];
  const sheetRect = (r: ReturnType<typeof mount>) => {
    const stage = r.container.firstElementChild as HTMLElement;
    const s = stage.getBoundingClientRect();
    const m = (r.getByText("Cut").closest("[role=menu]") ?? r.getByText("Cut").parentElement) as HTMLElement;
    let el: HTMLElement = m;
    while (el.parentElement && el.parentElement !== stage) el = el.parentElement;
    const b = el.getBoundingClientRect();
    return { l: b.left - s.left, t: b.top - s.top, r: b.right - s.left, b: b.bottom - s.top, vis: getComputedStyle(el).visibility };
  };

  test("opens down-right of the cursor with room", async () => {
    const r = mount(() => (
      <Stage w={500} h={400}>
        <ContextMenu x={40} y={30} items={items} />
      </Stage>
    ));
    await expect.poll(() => sheetRect(r).vis).toBe("visible");
    expect(sheetRect(r)).toMatchObject({ l: 40, t: 30 });
  });

  test("flips up and left at the container's corner so its corner sits on the cursor", async () => {
    const r = mount(() => (
      <Stage w={500} h={400}>
        <ContextMenu x={480} y={390} items={items} />
      </Stage>
    ));
    await expect.poll(() => sheetRect(r).vis).toBe("visible");
    const s = sheetRect(r);
    expect(s.r).toBe(480);
    expect(s.b).toBe(390);
  });
});

describe("FloatingWindow", () => {
  test("dragging the title bar moves it, clamped inside the parent; the grip resizes, clamped to the minimum", async () => {
    const moves: { x: number; y: number }[] = [];
    const sizes: { w: number; h: number }[] = [];
    const r = mount(() => (
      <Stage w={600} h={400}>
        <FloatingWindow title="Bake" x={20} y={20} width={240} onMove={(p) => moves.push(p)} onResize={(s) => sizes.push(s)}>
          <div style={{ height: "120px" }}>body</div>
        </FloatingWindow>
      </Stage>
    ));
    const title = r.getByText("Bake");
    const win = title.closest("[style*='position: absolute']") as HTMLElement;
    const t = title.getBoundingClientRect();
    mouse(title, "mousedown", t.left + 5, t.top + 5);
    mouse(window, "mousemove", t.left + 105, t.top + 45);
    expect(moves.at(-1)).toEqual({ x: 120, y: 60 });
    mouse(window, "mousemove", t.left + 2000, t.top - 500);
    // Clamped: right edge at the parent's, top at 0.
    expect(moves.at(-1)).toEqual({ x: 600 - 240, y: 0 });
    mouse(window, "mouseup", 0, 0);
    expect(win.style.left).toBe("360px");
    const count = moves.length;
    mouse(window, "mousemove", 0, 0);
    expect(moves).toHaveLength(count);

    const grip = r.container.querySelector("[data-resize-grip]") as HTMLElement;
    const g = grip.getBoundingClientRect();
    const h0 = win.getBoundingClientRect().height;
    mouse(grip, "mousedown", g.left + 2, g.top + 2);
    mouse(window, "mousemove", g.left - 400, g.top + 32);
    expect(sizes.at(-1)).toEqual({ w: 200, h: Math.round(h0 + 30) });
    mouse(window, "mouseup", 0, 0);
    await expect.poll(() => Math.round(win.getBoundingClientRect().width)).toBe(200);
  });
});

describe("ToolRail", () => {
  test("dragging the grip re-docks to the nearest edge of the real parent", async () => {
    const [edge, setEdge] = createSignal<RailEdge>("left");
    const r = mount(() => (
      <Stage w={400} h={300}>
        <ToolRail tools={[{ id: "move", glyph: "M", label: "Move" }]} edge={edge()} onEdgeChange={setEdge} />
      </Stage>
    ));
    const stage = (r.container.firstElementChild as HTMLElement).getBoundingClientRect();
    const grip = r.getByTitle("Drag to dock");
    const g = grip.getBoundingClientRect();
    grip.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, button: 0, clientX: g.left + 2, clientY: g.top + 2 }));
    window.dispatchEvent(new PointerEvent("pointermove", { clientX: stage.left + 200, clientY: stage.bottom - 5 }));
    await expect.poll(() => edge()).toBe("bottom");
    expect(r.getByRole("toolbar").getAttribute("aria-orientation")).toBe("horizontal");
    window.dispatchEvent(new PointerEvent("pointermove", { clientX: stage.right - 5, clientY: stage.top + 150 }));
    expect(edge()).toBe("right");
    window.dispatchEvent(new PointerEvent("pointerup", {}));
    window.dispatchEvent(new PointerEvent("pointermove", { clientX: stage.left + 200, clientY: stage.top + 5 }));
    expect(edge()).toBe("right");
  });
});
