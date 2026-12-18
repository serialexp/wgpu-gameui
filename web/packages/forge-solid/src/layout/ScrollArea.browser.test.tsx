// The Modal's Tab trap filters by offsetParent and ScrollArea measures and scrolls: both need
// real layout, so Chromium.

import { render } from "@solidjs/testing-library";
import { createSignal, For } from "solid-js";
import { afterEach, describe, expect, test } from "vitest";
import { Modal } from "./Modal.tsx";
import { ScrollArea } from "./ScrollArea.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

const tab = (shiftKey = false) =>
  (document.activeElement as HTMLElement).dispatchEvent(
    new KeyboardEvent("keydown", { key: "Tab", shiftKey, bubbles: true, cancelable: true }),
  );

describe("Modal", () => {
  test("Tab and Shift+Tab wrap inside the card, skipping hidden and aria-disabled controls", () => {
    const result = render(() => (
      <Modal title="Trap" inline={false}>
        <input aria-label="first" />
        <input aria-label="hidden" style={{ display: "none" }} />
        <input aria-label="middle" />
        <span tabIndex={0} aria-label="off" aria-disabled="true" />
        <input aria-label="last" />
      </Modal>
    ));
    cleanup = result.unmount;
    const first = result.getByLabelText("first");
    const last = result.getByLabelText("last");
    expect(document.activeElement).toBe(first);
    tab(true);
    expect(document.activeElement).toBe(last);
    tab();
    expect(document.activeElement).toBe(first);
    result.getByLabelText("middle").focus();
    expect(tab()).toBe(true);
    expect(document.activeElement).toBe(result.getByLabelText("middle"));
  });

  test("a card with nothing to focus keeps focus on itself", () => {
    const result = render(() => <Modal title="Empty">Nothing here.</Modal>);
    cleanup = result.unmount;
    const card = result.getByRole("dialog");
    expect(document.activeElement).toBe(card);
    expect(tab()).toBe(false);
    expect(document.activeElement).toBe(card);
  });
});

const rows = (n: number) => Array.from({ length: n }, (_, i) => `row ${i}`);

function mountArea(count: number, opts: { overlay?: boolean; fade?: boolean } = {}) {
  const [items, setItems] = createSignal(rows(count));
  const result = render(() => (
    <ScrollArea height={120} overlay={opts.overlay} fade={opts.fade}>
      <For each={items()}>{(r) => <div style={{ height: "20px" }}>{r}</div>}</For>
    </ScrollArea>
  ));
  cleanup = result.unmount;
  const scroller = result.getByText("row 0").parentElement as HTMLElement;
  const thumb = result.container.querySelector("[data-scroll-thumb]") as HTMLElement;
  return { result, scroller, thumb, setItems };
}

describe("ScrollArea", () => {
  test("the thumb shows only when the content overflows, and follows content changes", async () => {
    const { thumb, setItems } = mountArea(3);
    await expect.poll(() => thumb.style.display).toBe("none");
    setItems(rows(50));
    await expect.poll(() => thumb.style.display).toBe("block");
    await expect.poll(() => thumb.getBoundingClientRect().height).toBeGreaterThanOrEqual(22);
    setItems(rows(2));
    await expect.poll(() => thumb.style.display).toBe("none");
  });

  test("step keys and the wheel settle to their target", async () => {
    const { result, scroller } = mountArea(50);
    result.getByText("▼").click();
    await expect.poll(() => scroller.scrollTop).toBe(34);
    result.getByText("▼").click();
    result.getByText("▲").click();
    result.getByText("▼").click();
    await expect.poll(() => scroller.scrollTop).toBe(68);
    const wheel = new WheelEvent("wheel", { deltaY: 100, bubbles: true, cancelable: true });
    scroller.dispatchEvent(wheel);
    expect(wheel.defaultPrevented).toBe(true);
    await expect.poll(() => scroller.scrollTop).toBe(168);
    const zoom = new WheelEvent("wheel", { deltaY: 100, ctrlKey: true, bubbles: true, cancelable: true });
    scroller.dispatchEvent(zoom);
    expect(zoom.defaultPrevented).toBe(false);
  });

  test("the wheel at the end is left to the page", async () => {
    const { scroller } = mountArea(50);
    const max = scroller.scrollHeight - scroller.clientHeight;
    scroller.dispatchEvent(new WheelEvent("wheel", { deltaY: 10_000, bubbles: true, cancelable: true }));
    await expect.poll(() => scroller.scrollTop).toBe(max);
    const more = new WheelEvent("wheel", { deltaY: 100, bubbles: true, cancelable: true });
    scroller.dispatchEvent(more);
    expect(more.defaultPrevented).toBe(false);
  });

  test("dragging the thumb to the bottom of the track scrolls to the end", async () => {
    const { scroller, thumb } = mountArea(50);
    await expect.poll(() => thumb.style.display).toBe("block");
    const box = thumb.getBoundingClientRect();
    thumb.dispatchEvent(new MouseEvent("mousedown", { clientX: box.x + 2, clientY: box.y + 2, bubbles: true }));
    window.dispatchEvent(new MouseEvent("mousemove", { clientX: box.x + 2, clientY: box.y + 500 }));
    window.dispatchEvent(new MouseEvent("mouseup"));
    await expect.poll(() => scroller.scrollTop).toBe(scroller.scrollHeight - scroller.clientHeight);
  });

  test("--scroll-gutter: 13px for a persistent overlay, 0 for a gutter column or a fading bar", () => {
    const gutter = (s: HTMLElement) => s.style.getPropertyValue("--scroll-gutter");
    expect(gutter(mountArea(5).scroller)).toBe("0px");
    cleanup?.();
    expect(gutter(mountArea(5, { overlay: true }).scroller)).toBe("13px");
    cleanup?.();
    expect(gutter(mountArea(5, { overlay: true, fade: true }).scroller)).toBe("0px");
  });

  test("a fading overlay bar wakes on mount and scroll, then goes back to sleep", async () => {
    const { scroller, thumb } = mountArea(50, { overlay: true, fade: true });
    const bar = thumb.parentElement as HTMLElement;
    await expect.poll(() => bar.style.opacity, { timeout: 3000 }).toBe("0");
    scroller.scrollTop = 40;
    scroller.dispatchEvent(new Event("scroll"));
    await expect.poll(() => bar.style.opacity).toBe("1");
    await expect.poll(() => bar.style.opacity, { timeout: 3000 }).toBe("0");
  });
});
