import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { afterEach, describe, expect, test, vi } from "vitest";
import { NumberField } from "./NumberField.tsx";
import { ProgressBar } from "./ProgressBar.tsx";
import { Slider } from "./Slider.tsx";
import { VectorField } from "./VectorField.tsx";

describe("NumberField", () => {
  function setup(extra: { min?: number; max?: number } = {}) {
    const [n, setN] = createSignal(1.25);
    const onChange = vi.fn(setN);
    const utils = render(() => (
      <NumberField label="Scale" value={n()} step={0.25} min={extra.min} max={extra.max} unit="m" onChange={onChange} />
    ));
    const input = utils.getByLabelText("Scale") as HTMLInputElement;
    return { ...utils, input, n, onChange };
  }

  test("shows the value at its precision, with the unit", () => {
    const { input, getByText } = setup();
    expect(input.value).toBe("1.25");
    expect(getByText("m")).toBeInTheDocument();
  });

  test("↑/↓ step, ⇧ ten steps; the stepper keys step once", () => {
    const { input, n, getByRole } = setup();
    fireEvent.keyDown(input, { key: "ArrowUp" });
    expect(n()).toBe(1.5);
    fireEvent.keyDown(input, { key: "ArrowDown", shiftKey: true });
    expect(n()).toBe(-1);
    expect(input.value).toBe("-1.00");
    fireEvent.click(getByRole("button", { name: "▴" }));
    expect(n()).toBe(-0.75);
    fireEvent.click(getByRole("button", { name: "▾" }));
    expect(n()).toBe(-1);
  });

  test("typing commits on Enter or blur, clamped; junk and Escape revert", () => {
    const { input, n, onChange } = setup({ min: 0, max: 10 });
    fireEvent.input(input, { target: { value: "42" } });
    expect(onChange).not.toHaveBeenCalled();
    fireEvent.keyDown(input, { key: "Enter" });
    expect(n()).toBe(10);
    expect(input.value).toBe("10.00");
    fireEvent.input(input, { target: { value: "3.5" } });
    fireEvent.blur(input);
    expect(n()).toBe(3.5);
    fireEvent.input(input, { target: { value: "abc" } });
    fireEvent.blur(input);
    expect(n()).toBe(3.5);
    expect(input.value).toBe("3.50");
    fireEvent.input(input, { target: { value: "7" } });
    fireEvent.keyDown(input, { key: "Escape" });
    expect(input.value).toBe("3.50");
    fireEvent.blur(input);
    expect(onChange).toHaveBeenCalledTimes(2);
  });
});

describe("Slider", () => {
  function setup(mixed = false) {
    const [v, setV] = createSignal(0.42);
    const onChange = vi.fn(setV);
    const utils = render(() => <Slider label="Roughness" value={v()} mixed={mixed} onChange={onChange} />);
    const slider = utils.getByRole("slider");
    const track = slider.firstElementChild as HTMLElement;
    track.getBoundingClientRect = () => ({ left: 100, width: 200, top: 0, bottom: 5, right: 300, height: 5 }) as DOMRect;
    return { ...utils, slider, v, onChange };
  }

  test("arrows step 0.01 (⇧ 0.1), Home/End go to the ends, the readout follows", () => {
    const { slider, v, getByText } = setup();
    expect(slider).toHaveAttribute("aria-valuenow", "0.42");
    expect(getByText("0.42")).toBeInTheDocument();
    fireEvent.keyDown(slider, { key: "ArrowRight" });
    expect(v()).toBe(0.43);
    fireEvent.keyDown(slider, { key: "ArrowDown", shiftKey: true });
    expect(v()).toBe(0.33);
    fireEvent.keyDown(slider, { key: "End" });
    expect(v()).toBe(1);
    fireEvent.keyDown(slider, { key: "ArrowUp" });
    expect(v()).toBe(1);
    fireEvent.keyDown(slider, { key: "Home" });
    expect(v()).toBe(0);
    expect(getByText("0.00")).toBeInTheDocument();
  });

  test("a press sets the value where it lands, and the drag follows the window until release", () => {
    const { slider, v, onChange } = setup();
    fireEvent.mouseDown(slider, { clientX: 150 });
    expect(v()).toBe(0.25);
    fireEvent.mouseMove(window, { clientX: 400 });
    expect(v()).toBe(1);
    fireEvent.mouseMove(window, { clientX: 0 });
    expect(v()).toBe(0);
    fireEvent.mouseUp(window);
    fireEvent.mouseMove(window, { clientX: 200 });
    expect(onChange).toHaveBeenCalledTimes(3);
  });

  test("mixed shows a dash and takes neither keys nor drags", () => {
    const { slider, onChange, getByText } = setup(true);
    expect(getByText("—")).toBeInTheDocument();
    expect(slider).not.toHaveAttribute("aria-valuenow");
    expect(slider).toHaveAttribute("tabindex", "-1");
    expect(slider.firstElementChild?.children).toHaveLength(0);
    fireEvent.keyDown(slider, { key: "ArrowRight" });
    fireEvent.mouseDown(slider, { clientX: 150 });
    expect(onChange).not.toHaveBeenCalled();
  });
});

describe("VectorField", () => {
  test("labels the axes by count, and an axis tag scrubs its own value by step", () => {
    const [pos, setPos] = createSignal([12.4, 0, -3.25]);
    const onChange = vi.fn(setPos);
    const { getByText } = render(() => <VectorField label="Position" value={pos()} onChange={onChange} />);
    expect(getByText("12.40")).toBeInTheDocument();
    expect(getByText("-3.25")).toBeInTheDocument();
    const y = getByText("Y");
    fireEvent.mouseDown(y, { clientX: 10 });
    // The press itself reports the unchanged value, as upstream's useDrag does.
    expect(onChange).toHaveBeenLastCalledWith([12.4, 0, -3.25]);
    const cell = y.parentElement as HTMLElement;
    expect(cell.getAttribute("style")).toContain("var(--accent)");
    fireEvent.mouseMove(window, { clientX: 30 });
    expect(pos()).toEqual([12.4, 1, -3.25]);
    fireEvent.mouseMove(window, { clientX: 0 });
    expect(pos()).toEqual([12.4, -0.5, -3.25]);
    fireEvent.mouseUp(window);
    expect(cell.getAttribute("style")).not.toContain("var(--accent)");
    fireEvent.mouseMove(window, { clientX: 100 });
    expect(onChange).toHaveBeenCalledTimes(3);
  });

  test("two values get X and Y; axes overrides the letters", () => {
    const { getByText, queryByText } = render(() => (
      <>
        <VectorField value={[1, 2]} />
        <VectorField value={[0, 0, 0]} axes={["U", "V", "W"]} />
      </>
    ));
    expect(getByText("X")).toBeInTheDocument();
    expect(queryByText("Z")).toBeNull();
    expect(getByText("W")).toBeInTheDocument();
  });
});

describe("ProgressBar", () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  test("determinate: the fill and the readout show the value", () => {
    const { getByText, container } = render(() => <ProgressBar label="Baking" value={0.62} />);
    expect(getByText("62%")).toBeInTheDocument();
    const bar = container.firstElementChild?.lastElementChild as HTMLElement;
    expect((bar.firstElementChild as HTMLElement).style.width).toBe("62%");
  });

  test("indeterminate: no readout, and the sweep steps on a 120ms clock until unmounted", () => {
    vi.useFakeTimers();
    const { queryByText, container, unmount } = render(() => <ProgressBar label="Baking" value={0.62} indeterminate />);
    expect(queryByText("62%")).toBeNull();
    const sweep = () => (container.firstElementChild?.lastElementChild?.firstElementChild as HTMLElement).style.left;
    expect(sweep()).toBe("-34%");
    vi.advanceTimersByTime(120);
    expect(sweep()).toBe("-31%");
    vi.advanceTimersByTime(120 * 12);
    expect(sweep()).toBe("5%");
    unmount();
    expect(vi.getTimerCount()).toBe(0);
  });
});
