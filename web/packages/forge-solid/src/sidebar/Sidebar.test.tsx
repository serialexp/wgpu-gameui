import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal, Show } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { DockSection } from "./DockSection.tsx";
import { DockStack } from "./DockStack.tsx";

const entries = (c: HTMLElement) => [...c.querySelectorAll<HTMLElement>("[data-dock-entry]")];
const headers = (c: HTMLElement) => [...c.querySelectorAll<HTMLElement>("[data-dock-section-header]")];
// jsdom reads `border-top: none` back as "medium" (the width); the style is what matters.
const noTop = (h: HTMLElement) => h.style.borderTopStyle === "none";
// …and `flex: none` as its longhand.
const FLEX_NONE = "0 0 auto";
// The stack's children in order: "S" for a splitter, else the section's title.
const layout = (c: HTMLElement) =>
  [...((c.firstElementChild as HTMLElement).children as HTMLCollectionOf<HTMLElement>)].map((el) =>
    el.hasAttribute("data-dock-entry") ? (el.querySelector("[data-dock-section-header] span + span")?.textContent ?? "?") : "S",
  );

describe("DockSection (standalone)", () => {
  test("renders title, count, toolbar and body; the header calls onToggle, the actions don't", () => {
    const onToggle = vi.fn();
    const onAction = vi.fn();
    const { getByText } = render(() => (
      <DockSection
        title="Outliner"
        count={12}
        toolbar={<span>filter</span>}
        actions={<button type="button" onClick={onAction}>add</button>}
        onToggle={onToggle}
      >
        <span>rows</span>
      </DockSection>
    ));
    for (const t of ["Outliner", "12", "filter", "rows"]) getByText(t);
    fireEvent.click(getByText("Outliner"));
    expect(onToggle).toHaveBeenCalledTimes(1);
    fireEvent.click(getByText("add"));
    expect(onAction).toHaveBeenCalledTimes(1);
    expect(onToggle).toHaveBeenCalledTimes(1);
  });

  test("collapsed hides the toolbar and body; first drops the top edge", () => {
    const { container, queryByText } = render(() => (
      <DockSection title="Layers" collapsed first toolbar={<span>filter</span>}>
        <span>rows</span>
      </DockSection>
    ));
    expect(queryByText("rows")).toBeNull();
    expect(queryByText("filter")).toBeNull();
    const h = headers(container)[0];
    expect(noTop(h)).toBe(true);
    expect(h.style.cursor).toBe("default");
  });
});

describe("DockStack", () => {
  test("splitters sit between adjacent growing sections; the first has no top edge", () => {
    const { container } = render(() => (
      <DockStack>
        <DockSection title="A">a</DockSection>
        <DockSection title="B" weight={2}>
          b
        </DockSection>
        <DockSection title="C" fixed>
          c
        </DockSection>
        <DockSection title="D">d</DockSection>
      </DockStack>
    ));
    expect(layout(container)).toEqual(["A", "S", "B", "C", "D"]);
    const [a, b, c] = entries(container);
    expect(a.style.flex).toBe("1 1 0px");
    expect(b.style.flex).toBe("2 1 0px");
    expect(c.style.flex).toBe(FLEX_NONE);
    expect(a.style.minHeight).toBe("88px");
    expect(headers(container).map(noTop)).toEqual([true, false, false, false]);
  });

  test("the header collapses its section, which drops its splitters and its flex", () => {
    const { container, getByText, queryByText } = render(() => (
      <DockStack>
        <DockSection title="A">a</DockSection>
        <DockSection title="B">b</DockSection>
        <DockSection title="C" defaultCollapsed>
          c
        </DockSection>
      </DockStack>
    ));
    expect(layout(container)).toEqual(["A", "S", "B", "C"]);
    expect(queryByText("c")).toBeNull();
    fireEvent.click(getByText("C"));
    getByText("c");
    expect(layout(container)).toEqual(["A", "S", "B", "S", "C"]);
    fireEvent.click(getByText("B"));
    expect(queryByText("b")).toBeNull();
    expect(layout(container)).toEqual(["A", "B", "C"]);
    expect(entries(container)[1].style.flex).toBe(FLEX_NONE);
  });

  test("a section added later joins in place, and the first stays first", () => {
    const [extra, setExtra] = createSignal(false);
    const { container } = render(() => (
      <DockStack>
        <Show when={extra()}>
          <DockSection title="Z">z</DockSection>
        </Show>
        <DockSection title="A">a</DockSection>
        <DockSection title="B">b</DockSection>
      </DockStack>
    ));
    expect(layout(container)).toEqual(["A", "S", "B"]);
    setExtra(true);
    expect(layout(container)).toEqual(["Z", "S", "A", "S", "B"]);
    expect(headers(container).map(noTop)).toEqual([true, false, false]);
  });

  test("minHeight sets the wrapper's minimum", () => {
    const { container } = render(() => (
      <DockStack>
        <DockSection title="A" minHeight={40}>
          a
        </DockSection>
      </DockStack>
    ));
    expect(entries(container)[0].style.minHeight).toBe("62px");
  });
});
