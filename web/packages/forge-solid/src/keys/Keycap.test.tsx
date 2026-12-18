import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { FilterChip } from "./FilterChip.tsx";
import { Keycap } from "./Keycap.tsx";
import { Toolbar } from "./Toolbar.tsx";

describe("Keycap", () => {
  test("cap draws a raised cap per key", () => {
    const { container } = render(() => <Keycap keys={["⇧", "Ctrl", "F"]} />);
    const caps = container.firstElementChild?.children ?? [];
    expect(Array.from(caps).map((c) => c.textContent)).toEqual(["⇧", "Ctrl", "F"]);
  });

  test("flat is one mono run, inked by context", () => {
    const { container } = render(() => (
      <>
        <Keycap variant="flat" keys={["Ctrl", "S"]} />
        <Keycap variant="flat" context="disabled" keys={["Ctrl", "Z"]} />
      </>
    ));
    const [idle, off] = Array.from(container.children) as HTMLElement[];
    expect(idle.textContent).toBe("Ctrl S");
    expect(idle.children).toHaveLength(0);
    expect(idle.style.color).toBe("var(--ink-shortcut)");
    expect(off.style.color).toBe("var(--ink-disabled-key)");
  });
});

describe("FilterChip", () => {
  test("click, Enter and Space ask for the other state; aria-pressed follows on", () => {
    const [on, setOn] = createSignal(false);
    const onChange = vi.fn((v: boolean) => setOn(v));
    const { getByRole } = render(() => (
      <FilterChip on={on()} onChange={onChange}>
        warn
      </FilterChip>
    ));
    const chip = getByRole("button", { name: "warn" });
    expect(chip).toHaveAttribute("aria-pressed", "false");
    fireEvent.click(chip);
    expect(onChange).toHaveBeenLastCalledWith(true);
    expect(chip).toHaveAttribute("aria-pressed", "true");
    fireEvent.keyDown(chip, { key: "Enter" });
    expect(onChange).toHaveBeenLastCalledWith(false);
    fireEvent.keyDown(chip, { key: " " });
    expect(onChange).toHaveBeenLastCalledWith(true);
    fireEvent.keyDown(chip, { key: "a" });
    expect(onChange).toHaveBeenCalledTimes(3);
  });

  test("controlled: without onChange nothing changes", () => {
    const { getByRole } = render(() => <FilterChip on>info</FilterChip>);
    const chip = getByRole("button");
    fireEvent.click(chip);
    expect(chip).toHaveAttribute("aria-pressed", "true");
  });
});

describe("Toolbar", () => {
  const tools = [
    { id: "select", glyph: "⌖", title: "Select" },
    { id: "move", glyph: "arrows-out-cardinal", title: "Move" },
    { id: "s", separator: true },
    { id: "paint", glyph: "✎", title: "Paint" },
  ];

  test("one tool held; picking calls onChange with its id", () => {
    const [value, setValue] = createSignal("move");
    const onChange = vi.fn(setValue);
    const { getAllByRole, getByTitle } = render(() => <Toolbar tools={tools} value={value()} onChange={onChange} />);
    // The separator is not a key.
    expect(getAllByRole("button")).toHaveLength(3);
    expect(getByTitle("Move")).toHaveAttribute("aria-pressed", "true");
    expect(getByTitle("Select")).not.toHaveAttribute("aria-pressed");
    expect(getByTitle("Move").querySelector("i")?.className).toBe("ph ph-arrows-out-cardinal");
    fireEvent.click(getByTitle("Paint"));
    expect(onChange).toHaveBeenCalledWith("paint");
    expect(getByTitle("Paint")).toHaveAttribute("aria-pressed", "true");
    expect(getByTitle("Move")).not.toHaveAttribute("aria-pressed");
  });

  test("vertical stacks the strip and turns separators horizontal", () => {
    const { container } = render(() => <Toolbar tools={tools} vertical />);
    const strip = container.firstElementChild as HTMLElement;
    expect(strip.style.flexDirection).toBe("column");
    const separator = strip.children[2] as HTMLElement;
    expect(separator.style.height).toBe("1px");
  });
});
