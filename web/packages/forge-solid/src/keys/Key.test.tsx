import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { Key, type KeyTone } from "./Key.tsx";

const plinthOf = (face: HTMLElement) => face.parentElement as HTMLElement;

describe("Key", () => {
  test("a key with onClick is a focusable button; Enter clicks", () => {
    const onClick = vi.fn();
    const { getByRole } = render(() => <Key onClick={onClick}>Save</Key>);
    const key = getByRole("button", { name: "Save" });
    expect(key).toHaveAttribute("tabindex", "0");
    fireEvent.keyDown(key, { key: "Enter" });
    expect(onClick).toHaveBeenCalledTimes(1);
  });

  test("Space presses on keydown and clicks on keyup", () => {
    const onClick = vi.fn();
    const { getByRole } = render(() => (
      <Key onClick={onClick} travel={3}>
        Run
      </Key>
    ));
    const key = getByRole("button");
    expect(key.style.paddingTop).toBe("0px");
    expect(key.style.paddingBottom).toBe("3px");
    fireEvent.keyDown(key, { key: " " });
    // Pressed: the bottom padding moves to the top, the footprint stays.
    expect(key.style.paddingTop).toBe("3px");
    expect(key.style.paddingBottom).toBe("0px");
    expect(onClick).not.toHaveBeenCalled();
    fireEvent.keyUp(key, { key: " " });
    expect(onClick).toHaveBeenCalledTimes(1);
    expect(key.style.paddingTop).toBe("0px");
  });

  test("blur releases a Space press", () => {
    const { getByRole } = render(() => <Key onClick={() => {}}>Run</Key>);
    const key = getByRole("button");
    fireEvent.keyDown(key, { key: " " });
    expect(key.style.paddingBottom).toBe("0px");
    fireEvent.blur(key);
    expect(key.style.paddingBottom).toBe("var(--travel)");
  });

  test("without onClick it is not focusable, unless asked", () => {
    const { getByText } = render(() => (
      <>
        <Key>Plain</Key>
        <Key focusable>Reachable</Key>
        <Key onClick={() => {}} focusable={false}>
          Skipped
        </Key>
      </>
    ));
    expect(plinthOf(getByText("Plain"))).not.toHaveAttribute("tabindex");
    expect(plinthOf(getByText("Plain"))).not.toHaveAttribute("role");
    expect(plinthOf(getByText("Reachable"))).toHaveAttribute("tabindex", "0");
    expect(plinthOf(getByText("Skipped"))).not.toHaveAttribute("tabindex");
  });

  test("disabled: not focusable, aria-disabled, no click by mouse or key", () => {
    const onClick = vi.fn();
    const { getByText } = render(() => (
      <Key onClick={onClick} disabled>
        Off
      </Key>
    ));
    const key = plinthOf(getByText("Off"));
    expect(key).toHaveAttribute("aria-disabled", "true");
    expect(key).not.toHaveAttribute("tabindex");
    fireEvent.click(key);
    fireEvent.keyDown(key, { key: "Enter" });
    fireEvent.mouseDown(key);
    expect(onClick).not.toHaveBeenCalled();
    expect(key.style.opacity).toBe("0.45");
    expect(key.style.paddingTop).toBe("0px");
  });

  test("held is aria-pressed and stays down", () => {
    const { getByRole } = render(() => (
      <Key onClick={() => {}} held>
        Snap
      </Key>
    ));
    const key = getByRole("button");
    expect(key).toHaveAttribute("aria-pressed", "true");
    expect(key.style.paddingBottom).toBe("0px");
  });

  test("the mouse presses until it is released or leaves; a click fires", () => {
    const onClick = vi.fn();
    const { getByRole } = render(() => <Key onClick={onClick}>Go</Key>);
    const key = getByRole("button");
    fireEvent.mouseDown(key);
    expect(key.style.paddingBottom).toBe("0px");
    fireEvent.mouseLeave(key);
    expect(key.style.paddingBottom).toBe("var(--travel)");
    fireEvent.mouseDown(key);
    fireEvent.mouseUp(key);
    fireEvent.click(key);
    expect(key.style.paddingBottom).toBe("var(--travel)");
    expect(onClick).toHaveBeenCalledTimes(1);
  });

  test("hover takes the hover face; held keys don't hover", () => {
    const [held, setHeld] = createSignal(false);
    const { getByText } = render(() => <Key held={held()}>Hover</Key>);
    const face = getByText("Hover");
    fireEvent.mouseEnter(plinthOf(face));
    expect(face.style.background).toBe("var(--key-face-hover)");
    setHeld(true);
    expect(face.style.background).toBe("var(--key-face-pressed)");
    expect(face.style.color).toBe("var(--ink-max)");
  });

  test("props stay reactive: tone, size and the click handler follow their signals", () => {
    const [tone, setTone] = createSignal<KeyTone>("default");
    const [size, setSize] = createSignal<number | undefined>(undefined);
    const first = vi.fn();
    const second = vi.fn();
    const [handler, setHandler] = createSignal<(() => void) | undefined>(first);
    const { getByText } = render(() => (
      <Key tone={tone()} size={size()} onClick={handler()}>
        K
      </Key>
    ));
    const face = getByText("K");
    expect(face.style.background).toBe("var(--key-face)");
    setTone("sunken");
    expect(face.style.color).toBe("var(--ink-muted)");
    setSize(24);
    expect(face.style.width).toBe("24px");
    expect(face.style.padding).toBe("0px");
    fireEvent.click(plinthOf(face));
    setHandler(() => second);
    fireEvent.click(plinthOf(face));
    expect(first).toHaveBeenCalledTimes(1);
    expect(second).toHaveBeenCalledTimes(1);
    setHandler(undefined);
    expect(plinthOf(face)).not.toHaveAttribute("role");
  });

  test("style and faceStyle are applied last, in React form", () => {
    const { getByText } = render(() => (
      <Key style={{ borderTopRightRadius: 0, marginLeft: 4 }} faceStyle={{ "border-top-right-radius": "0" }} color="red">
        S
      </Key>
    ));
    const face = getByText("S");
    expect(plinthOf(face).style.borderTopRightRadius).toBe("0px");
    expect(plinthOf(face).style.marginLeft).toBe("4px");
    expect(face.style.borderTopRightRadius).toBe("0px");
    expect(face.style.color).toBe("red");
  });

  test("ring forces the focus outline; hollow keys draw it tight", () => {
    const { getByText } = render(() => (
      <>
        <Key ring>A</Key>
        <Key ring hollow>
          B
        </Key>
      </>
    ));
    expect(plinthOf(getByText("A")).style.outlineOffset).toBe("var(--focus-offset)");
    expect(plinthOf(getByText("B")).style.outlineOffset).toBe("var(--focus-offset-tight)");
    // A hollow key has no plinth (jsdom reads `transparent` back as `none`).
    expect(plinthOf(getByText("A")).style.background).toBe("var(--plinth)");
    expect(plinthOf(getByText("B")).style.background).not.toContain("--plinth");
  });
});
