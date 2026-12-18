// SplitView, TouchSheet and ChipRail follow their container's measured width or scroll, and
// Composer grows with its text: all need real layout, so Chromium.

import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { afterEach, describe, expect, test } from "vitest";
import { ChipRail } from "./ChipRail.tsx";
import { Composer } from "./Composer.tsx";
import { SplitView } from "./SplitView.tsx";
import { TouchSheet } from "./TouchSheet.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

describe("SplitView", () => {
  test("stacks below the breakpoint, pushes the detail over the list, and never remounts the list", async () => {
    const [width, setWidth] = createSignal(900);
    const [show, setShow] = createSignal(false);
    const result = render(() => (
      <div style={{ width: `${width()}px`, height: "300px", display: "flex" }}>
        <SplitView
          master={<input aria-label="filter" />}
          detail={<span>detail</span>}
          showDetail={show()}
          empty={<span>none</span>}
        />
      </div>
    ));
    cleanup = result.unmount;
    const root = result.container.querySelector("[data-split]") as HTMLElement;
    const input = result.getByLabelText("filter") as HTMLInputElement;
    input.value = "typed";
    await expect.poll(() => root.dataset.split).toBe("side");
    result.getByText("detail");

    setWidth(500);
    await expect.poll(() => root.dataset.split).toBe("stack");
    expect(result.queryByText("detail")).toBeNull();
    expect(result.getByLabelText("filter")).toBe(input);
    expect(input.value).toBe("typed");

    setShow(true);
    result.getByText("detail");
    expect((input.parentElement as HTMLElement).getAttribute("aria-hidden")).toBe("true");
    expect((input.parentElement as HTMLElement).style.transform).toBe("translateX(-25%)");

    setWidth(800);
    await expect.poll(() => root.dataset.split).toBe("side");
    expect(result.getByLabelText("filter")).toBe(input);
    expect((input.parentElement as HTMLElement).hasAttribute("aria-hidden")).toBe(false);
  });
});

describe("TouchSheet", () => {
  test('layout="auto" is a form card from 600px wide and a bottom sheet below', async () => {
    const [width, setWidth] = createSignal(800);
    const result = render(() => (
      <div style={{ position: "relative", width: `${width()}px`, height: "500px" }}>
        <TouchSheet title="New conversation" contained>
          <span>row</span>
        </TouchSheet>
      </div>
    ));
    cleanup = result.unmount;
    const grabber = () => result.container.querySelector("[data-grabber]");
    // The card is content-box, as upstream's is: its 1px borders sit outside `width`.
    await expect.poll(grabber).toBeNull();
    expect(result.getByRole("dialog").getBoundingClientRect().width).toBe(562);
    setWidth(400);
    await expect.poll(grabber).not.toBeNull();
    expect(result.getByRole("dialog").getBoundingClientRect().width).toBe(400);
  });

  test("a narrow container gets a bottom sheet from the first render, not after the observer", () => {
    const result = render(() => (
      <div style={{ position: "relative", width: "390px", height: "500px" }}>
        <TouchSheet title="t" contained />
      </div>
    ));
    cleanup = result.unmount;
    // Synchronously, before any ResizeObserver callback can run.
    expect(result.container.querySelector("[data-grabber]")).not.toBeNull();
    expect(result.getByRole("dialog").getBoundingClientRect().width).toBe(390);
  });

  test("a change of `view` scrolls the body back to the top; content changes within a view don't", async () => {
    const [view, setView] = createSignal("project");
    const [rows, setRows] = createSignal(40);
    const result = render(() => (
      <div style={{ position: "relative", width: "800px", height: "400px" }}>
        <TouchSheet title="t" contained view={view()}>
          {Array.from({ length: rows() }, (_, i) => (
            <div style={{ height: "44px" }}>row {i}</div>
          ))}
        </TouchSheet>
      </div>
    ));
    cleanup = result.unmount;
    const body = result.getByRole("dialog").lastElementChild as HTMLElement;
    body.scrollTop = 500;
    expect(body.scrollTop).toBe(500);
    setRows(41);
    expect(body.scrollTop).toBe(500);
    setView("browse");
    expect(body.scrollTop).toBe(0);
  });

  test("fill: the surface takes the height the scrim leaves", async () => {
    const result = render(() => (
      <div style={{ position: "relative", width: "800px", height: "500px" }}>
        <TouchSheet title="t" contained layout="form" fill />
      </div>
    ));
    cleanup = result.unmount;
    // 500 less the form card's 72px top and 24px bottom padding.
    expect(result.getByRole("dialog").getBoundingClientRect().height).toBe(404);
  });

  test("a container just over 600px stays a form card (upstream flipped between layouts here)", async () => {
    const result = render(() => (
      <div style={{ position: "relative", width: "610px", height: "500px" }}>
        <TouchSheet title="t" contained />
      </div>
    ));
    cleanup = result.unmount;
    const seen: boolean[] = [];
    // Record the layout over several frames: it must settle on form and stay there.
    for (let i = 0; i < 10; i++) {
      await new Promise((r) => requestAnimationFrame(r));
      seen.push(result.container.querySelector("[data-grabber]") === null);
    }
    expect(seen.slice(2)).toEqual(Array(8).fill(true));
  });
});

describe("ChipRail", () => {
  test("edges fade only where the rail scrolls on", async () => {
    const items = Array.from({ length: 12 }, (_, i) => ({ id: `c${i}`, label: `Chip number ${i}` }));
    const result = render(() => (
      <div style={{ width: "240px" }}>
        <ChipRail items={items} />
      </div>
    ));
    cleanup = result.unmount;
    const rail = result.getByRole("group");
    const mask = () => rail.style.maskImage || rail.style.getPropertyValue("-webkit-mask-image");
    await expect.poll(mask).toContain("transparent 100%");
    expect(mask()).not.toContain("transparent 0");
    rail.scrollLeft = rail.scrollWidth;
    fireEvent.scroll(rail);
    await expect.poll(mask).toContain("transparent 0");
    expect(mask()).not.toContain("transparent 100%");
  });
});

describe("Composer", () => {
  test("the well is one 44pt line and grows with the text up to six lines", () => {
    const [value, setValue] = createSignal("");
    const result = render(() => (
      <div style={{ width: "360px" }}>
        <Composer value={value()} onChange={setValue} />
      </div>
    ));
    cleanup = result.unmount;
    const ta = result.container.querySelector("textarea") as HTMLTextAreaElement;
    const one = ta.getBoundingClientRect().height;
    expect(one).toBe(44);
    setValue("a\nb\nc");
    expect(ta.getBoundingClientRect().height).toBe(88);
    setValue(Array.from({ length: 6 }, (_, i) => `line ${i}`).join("\n"));
    expect(ta.getBoundingClientRect().height).toBe(154);
    setValue(Array.from({ length: 20 }, (_, i) => `line ${i}`).join("\n"));
    expect(ta.getBoundingClientRect().height).toBe(154);
    setValue("");
    expect(ta.getBoundingClientRect().height).toBe(44);
  });
});
