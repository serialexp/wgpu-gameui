import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { Checkbox } from "./Checkbox.tsx";
import { Radio } from "./Radio.tsx";
import { Switch } from "./Switch.tsx";

/** The Key face inside a checkbox: plinth → face. */
const face = (box: HTMLElement) => box.firstElementChild?.firstElementChild as HTMLElement;

describe("Checkbox", () => {
  test("click and Space ask for the other state; aria-checked follows", () => {
    const [on, setOn] = createSignal(false);
    const onChange = vi.fn(setOn);
    const { getByRole } = render(() => <Checkbox checked={on()} onChange={onChange} label="Cast shadows" />);
    const box = getByRole("checkbox", { name: "Cast shadows" });
    expect(box).toHaveAttribute("aria-checked", "false");
    expect(box).toHaveAttribute("tabindex", "0");
    fireEvent.click(box);
    expect(onChange).toHaveBeenLastCalledWith(true);
    expect(box).toHaveAttribute("aria-checked", "true");
    expect(face(box).textContent).toBe("✓");
    fireEvent.keyDown(box, { key: " " });
    expect(onChange).toHaveBeenLastCalledWith(false);
    fireEvent.keyDown(box, { key: "Enter" });
    expect(onChange).toHaveBeenCalledTimes(2);
  });

  test("mixed reads as mixed with a dash, never the accent", () => {
    const { getByRole } = render(() => <Checkbox mixed checked label="Children" />);
    const box = getByRole("checkbox");
    expect(box).toHaveAttribute("aria-checked", "mixed");
    expect(face(box).textContent).toBe("–");
    expect(face(box).getAttribute("style")).not.toContain("accent");
  });

  test("off is a socket that lights on hover", () => {
    const { getByRole } = render(() => <Checkbox label="Occlusion culling" />);
    const box = getByRole("checkbox");
    expect(face(box).getAttribute("style")).toContain("var(--socket-fill)");
    fireEvent.mouseEnter(box);
    expect(face(box).getAttribute("style")).toContain("var(--socket-fill-hover)");
    fireEvent.mouseLeave(box);
    expect(face(box).getAttribute("style")).not.toContain("var(--socket-fill-hover)");
  });

  test("disabled leaves the tab order and ignores presses", () => {
    const onChange = vi.fn();
    const { getByRole } = render(() => <Checkbox disabled onChange={onChange} label="Locked" />);
    const box = getByRole("checkbox");
    expect(box).toHaveAttribute("tabindex", "-1");
    expect(box).toHaveAttribute("aria-disabled", "true");
    fireEvent.click(box);
    fireEvent.keyDown(box, { key: " " });
    expect(onChange).not.toHaveBeenCalled();
  });
});

describe("Radio", () => {
  const options = [
    { value: "world", label: "World" },
    { value: "local", label: "Local" },
    { value: "parent", label: "Parent" },
  ];

  function setup(initial?: string) {
    const [v, setV] = createSignal(initial);
    const onChange = vi.fn(setV);
    const utils = render(() => <Radio options={options} value={v()} onChange={onChange} />);
    const radio = (name: string) => utils.getByRole("radio", { name });
    return { ...utils, onChange, radio, v };
  }

  test("one Tab stop: the selected option, or the first when none is", () => {
    const none = setup(undefined);
    expect(none.radio("World")).toHaveAttribute("tabindex", "0");
    expect(none.radio("Local")).toHaveAttribute("tabindex", "-1");
    none.unmount();
    const { radio } = setup("local");
    expect(radio("Local")).toHaveAttribute("tabindex", "0");
    expect(radio("Local")).toHaveAttribute("aria-checked", "true");
    expect(radio("World")).toHaveAttribute("tabindex", "-1");
    expect(radio("World")).toHaveAttribute("aria-checked", "false");
  });

  test("arrows select and move focus, wrapping; Space and click select", () => {
    const { radio, onChange, v } = setup("world");
    fireEvent.keyDown(radio("World"), { key: "ArrowUp" });
    expect(v()).toBe("parent");
    expect(document.activeElement).toBe(radio("Parent"));
    fireEvent.keyDown(radio("Parent"), { key: "ArrowRight" });
    expect(v()).toBe("world");
    expect(document.activeElement).toBe(radio("World"));
    fireEvent.keyDown(radio("Local"), { key: " " });
    expect(v()).toBe("local");
    fireEvent.click(radio("Parent"));
    expect(v()).toBe("parent");
    fireEvent.keyDown(radio("Parent"), { key: "a" });
    expect(onChange).toHaveBeenCalledTimes(4);
  });

  test("direction lays the group out in a row", () => {
    const { getByRole } = render(() => <Radio options={options} direction="row" />);
    expect(getByRole("radiogroup").style.flexDirection).toBe("row");
  });
});

describe("Switch", () => {
  test("click, Enter and Space flip it; aria-checked follows", () => {
    const [on, setOn] = createSignal(true);
    const onChange = vi.fn(setOn);
    const { getByRole } = render(() => <Switch on={on()} onChange={onChange} />);
    const sw = getByRole("switch");
    expect(sw).toHaveAttribute("aria-checked", "true");
    fireEvent.click(sw);
    expect(onChange).toHaveBeenLastCalledWith(false);
    expect(sw).toHaveAttribute("aria-checked", "false");
    expect((sw.firstElementChild as HTMLElement).style.justifyContent).toBe("flex-start");
    fireEvent.keyDown(sw, { key: "Enter" });
    expect(on()).toBe(true);
    fireEvent.keyDown(sw, { key: " " });
    expect(on()).toBe(false);
  });

  test("mark draws the switch alone: no role, no Tab stop, hidden, still showing on or off", () => {
    const [on, setOn] = createSignal(false);
    const { container, queryByRole } = render(() => <Switch on={on()} mark />);
    expect(queryByRole("switch")).toBeNull();
    const mark = container.firstElementChild as HTMLElement;
    expect(mark.getAttribute("aria-hidden")).toBe("true");
    expect(container.querySelector("[tabindex]")).toBeNull();
    const track = mark.firstElementChild as HTMLElement;
    expect(track.style.justifyContent).toBe("flex-start");
    setOn(true);
    expect(track.style.justifyContent).toBe("flex-end");
  });
});
