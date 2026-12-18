// HoverRef places its card from the term's measured box: Chromium.

import { fireEvent, render, screen } from "@solidjs/testing-library";
import { afterEach, describe, expect, test } from "vitest";
import { HoverRef } from "./HoverRef.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

const card = { title: "Oak", body: "Felled from mature oaks." };

describe("HoverRef placement", () => {
  test("opens below the term, aligned 10px left of it", async () => {
    const result = render(() => (
      <p style={{ position: "fixed", left: "100px", top: "40px", margin: "0" }}>
        <HoverRef card={card}>oak</HoverRef>
      </p>
    ));
    cleanup = result.unmount;
    const term = result.getByText("oak");
    fireEvent.focus(term);
    await new Promise(requestAnimationFrame);
    const r = term.getBoundingClientRect();
    const tip = (screen.getByRole("tooltip") as HTMLElement).getBoundingClientRect();
    expect(tip.left).toBeCloseTo(r.left - 10, 0);
    expect(tip.top).toBeCloseTo(r.bottom + 6, 0);
    expect(tip.width).toBe(240);
  });

  test("flips above when there is no room below, and clamps to the right edge", async () => {
    const result = render(() => (
      <p style={{ position: "fixed", right: "4px", bottom: "8px", margin: "0" }}>
        <HoverRef card={card}>oak</HoverRef>
      </p>
    ));
    cleanup = result.unmount;
    const term = result.getByText("oak");
    fireEvent.focus(term);
    await new Promise(requestAnimationFrame);
    const r = term.getBoundingClientRect();
    const tip = (screen.getByRole("tooltip") as HTMLElement).getBoundingClientRect();
    expect(tip.bottom).toBeCloseTo(r.top - 6, 0);
    expect(tip.right).toBeCloseTo(window.innerWidth - 6, 0);
  });

  test("follows its term when the page scrolls", async () => {
    const result = render(() => (
      <div style={{ position: "fixed", inset: "0", overflow: "auto" }} data-testid="scroller">
        <div style={{ height: "3000px", "padding-top": "100px" }}>
          <HoverRef card={card}>oak</HoverRef>
        </div>
      </div>
    ));
    cleanup = result.unmount;
    const term = result.getByText("oak");
    fireEvent.focus(term);
    await new Promise(requestAnimationFrame);
    const scroller = result.getByTestId("scroller");
    scroller.scrollTop = 50;
    scroller.dispatchEvent(new Event("scroll"));
    const tip = (screen.getByRole("tooltip") as HTMLElement).getBoundingClientRect();
    expect(tip.top).toBeCloseTo(term.getBoundingClientRect().bottom + 6, 0);
  });
});
