// Presses and keys inside the package's surfaces (Modal/Sheet, MenuSheet, StatusBar drop-ups,
// SearchField's scope, FloatingWindow's title keys, FileDialog): every control inside must still get
// its own delegated handler, while the surface keeps the event from outer and window listeners, as
// upstream's React stopPropagation does.
import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal, Show } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { ContextMenu } from "../chrome/ContextMenu.tsx";
import { MenuSheet } from "../chrome/MenuSheet.tsx";
import { StatusBar } from "../chrome/StatusBar.tsx";
import { Dropdown } from "../forms/Dropdown.tsx";
import { SearchField } from "../forms/SearchField.tsx";
import { Slider } from "../forms/Slider.tsx";
import { Key } from "../keys/Key.tsx";
import { Modal } from "../layout/Modal.tsx";
import { FloatingWindow } from "../windows/FloatingWindow.tsx";

const pressed = (plinth: HTMLElement) => plinth.style.paddingBottom === "0px";

describe("controls inside a surface get their presses", () => {
  test("a Key inside a Modal shows its press", () => {
    const { getByRole } = render(() => (
      <Modal title="Rename" autoFocus={false} actions={<Key onClick={() => {}}>Rename</Key>} />
    ));
    const key = getByRole("button", { name: "Rename" });
    fireEvent.mouseDown(key);
    expect(pressed(key)).toBe(true);
    fireEvent.mouseUp(key);
    expect(pressed(key)).toBe(false);
  });

  test("a Slider inside a Modal drags", () => {
    const [v, setV] = createSignal(0.2);
    const { getByRole } = render(() => (
      <Modal title="Material" autoFocus={false}>
        <Slider label="Roughness" value={v()} onChange={setV} />
      </Modal>
    ));
    const slider = getByRole("slider");
    const track = slider.firstElementChild as HTMLElement;
    track.getBoundingClientRect = () => ({ left: 100, width: 200, top: 0, bottom: 5, right: 300, height: 5 }) as DOMRect;
    fireEvent.mouseDown(slider, { clientX: 200 });
    expect(v()).toBe(0.5);
    fireEvent.mouseMove(window, { clientX: 250 });
    expect(v()).toBe(0.75);
    fireEvent.mouseUp(window);
  });

  test("a key inside a MenuSheet, a StatusBar drop-up and SearchField's scope presses", () => {
    const { getByText, getByRole } = render(() => (
      <>
        <MenuSheet items={[{ label: "Cut" }]} />
        <StatusBar zones={[{ content: "mem", detail: <Key onClick={() => {}}>Purge</Key> }]} />
        <SearchField scopes={[{ id: "a", label: "All" }]} scope="a" />
      </>
    ));
    fireEvent.click(getByRole("button", { name: /mem/ }));
    const purge = getByRole("button", { name: "Purge" });
    fireEvent.mouseDown(purge);
    expect(pressed(purge)).toBe(true);
    const scope = getByText("All").closest("[role=button]") as HTMLElement;
    fireEvent.mouseDown(scope);
    expect(pressed(scope)).toBe(true);
  });

  test("a delegated key handler inside a Modal runs before the Modal's Escape", () => {
    const order: string[] = [];
    const { getByLabelText } = render(() => (
      <Modal title="Find" autoFocus={false} onClose={() => order.push("modal")}>
        <input aria-label="q" onKeyDown={(e) => e.key === "Escape" && order.push("input")} />
      </Modal>
    ));
    fireEvent.keyDown(getByLabelText("q"), { key: "Escape" });
    expect(order).toEqual(["input", "modal"]);
  });
});

describe("surfaces still keep presses from the outside", () => {
  test("a press inside a Modal doesn't dismiss it; the backdrop does", () => {
    const onClose = vi.fn();
    const { getByRole } = render(() => (
      <Modal title="Rename" autoFocus={false} dismissOnBackdrop onClose={onClose}>
        body
      </Modal>
    ));
    const sheet = getByRole("dialog");
    fireEvent.mouseDown(sheet);
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.mouseDown(sheet.parentElement as HTMLElement);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  test("a press inside a ContextMenu keeps it open; outside closes it", () => {
    const onClose = vi.fn();
    const { getByText } = render(() => (
      <ContextMenu x={10} y={10} items={[{ label: "Copy" }, { label: "Paste" }]} onClose={onClose} />
    ));
    fireEvent.mouseDown(getByText("Copy"));
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.mouseDown(document.body);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  test("a press inside a surface stops before window and later document listeners", () => {
    const win = vi.fn();
    const doc = vi.fn();
    const { getByText } = render(() => <MenuSheet items={[{ label: "Cut" }]} />);
    window.addEventListener("mousedown", win);
    document.addEventListener("mousedown", doc);
    try {
      fireEvent.mouseDown(getByText("Cut"));
      expect(win).not.toHaveBeenCalled();
      expect(doc).not.toHaveBeenCalled();
      fireEvent.mouseDown(document.body);
      expect(win).toHaveBeenCalledTimes(1);
      expect(doc).toHaveBeenCalledTimes(1);
    } finally {
      window.removeEventListener("mousedown", win);
      document.removeEventListener("mousedown", doc);
    }
  });

  test("a FloatingWindow title key presses without starting a drag or focusing the window", () => {
    const onFocus = vi.fn();
    const onMove = vi.fn();
    const { getByTitle } = render(() => (
      <FloatingWindow title="Layers" onClose={() => {}} onFocus={onFocus} onMove={onMove} />
    ));
    const close = getByTitle("Close");
    fireEvent.mouseDown(close, { clientX: 5, clientY: 5 });
    fireEvent.mouseMove(window, { clientX: 50, clientY: 50 });
    fireEvent.mouseUp(window);
    expect(onFocus).not.toHaveBeenCalled();
    expect(onMove).not.toHaveBeenCalled();
  });

  test("a Dropdown inside a Modal opens, picks, and leaves the Modal open", () => {
    const onClose = vi.fn();
    const [v, setV] = createSignal("a");
    const [open] = createSignal(true);
    const { getByText, getAllByText } = render(() => (
      <Show when={open()}>
        <Modal title="Pick" autoFocus={false} dismissOnBackdrop onClose={onClose}>
          <Dropdown options={["a", "b"]} value={v()} onChange={setV} />
        </Modal>
      </Show>
    ));
    fireEvent.click(getAllByText("a")[0]);
    fireEvent.mouseDown(getByText("b"));
    fireEvent.click(getByText("b"));
    expect(v()).toBe("b");
    expect(onClose).not.toHaveBeenCalled();
  });
});
