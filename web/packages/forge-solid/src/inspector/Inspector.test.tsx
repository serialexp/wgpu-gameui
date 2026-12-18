import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { FileField } from "./FileField.tsx";
import { Inspector } from "./Inspector.tsx";
import { PropertyGroup } from "./PropertyGroup.tsx";
import { PropertyRow } from "./PropertyRow.tsx";

describe("FileField", () => {
  test("an empty well browses on click; the browse key browses; there is no clear key", () => {
    const onBrowse = vi.fn();
    const { getByText, getByTitle, queryByTitle } = render(() => <FileField onBrowse={onBrowse} />);
    expect(getByText("png · ktx2 · exr")).toBeTruthy();
    fireEvent.click(getByText("No file — click to browse"));
    expect(onBrowse).toHaveBeenCalledTimes(1);
    fireEvent.click(getByTitle("Browse"));
    expect(onBrowse).toHaveBeenCalledTimes(2);
    expect(queryByTitle("Clear")).toBeNull();
  });

  test("a linked file shows its name and meta, the well no longer browses, and × clears", () => {
    const onBrowse = vi.fn();
    const onClear = vi.fn();
    const { getByText, getByTitle } = render(() => (
      <FileField file={{ name: "rock_albedo.ktx2", meta: "2048² · 5.6 MB" }} onBrowse={onBrowse} onClear={onClear} />
    ));
    getByText("2048² · 5.6 MB");
    fireEvent.click(getByText("rock_albedo.ktx2"));
    expect(onBrowse).not.toHaveBeenCalled();
    fireEvent.click(getByTitle("Clear"));
    expect(onClear).toHaveBeenCalledTimes(1);
    expect(onBrowse).not.toHaveBeenCalled();
  });

  test("mixed reads Mixed with the file count, and never browses from the well", () => {
    const onBrowse = vi.fn();
    const { getByText } = render(() => <FileField mixed mixedCount={3} onBrowse={onBrowse} />);
    getByText("3 different files");
    fireEvent.click(getByText("Mixed"));
    expect(onBrowse).not.toHaveBeenCalled();
  });

  test("without onBrowse the browse key is not focusable", () => {
    const { getByTitle } = render(() => <FileField />);
    expect(getByTitle("Browse")).not.toHaveAttribute("tabindex");
  });
});

describe("PropertyGroup", () => {
  test("the header toggles the body; defaultOpen is read once", () => {
    const [open, setOpen] = createSignal(false);
    const { getByText, queryByText } = render(() => (
      <PropertyGroup title="Transform" summary="—" defaultOpen={open()}>
        <span>body</span>
      </PropertyGroup>
    ));
    expect(queryByText("body")).toBeNull();
    setOpen(true);
    expect(queryByText("body")).toBeNull();
    fireEvent.click(getByText("Transform"));
    getByText("body");
    getByText("—");
    fireEvent.click(getByText("Transform"));
    expect(queryByText("body")).toBeNull();
  });
});

describe("PropertyRow", () => {
  test("shows the value at its precision, steps with the keys, and scrubs from the label", () => {
    const [v, setV] = createSignal(1.5);
    const onChange = vi.fn((x: number) => setV(x));
    const { getByText } = render(() => (
      <PropertyRow label="Pos X" value={v()} step={0.5} precision={1} unit="m" onChange={onChange} />
    ));
    getByText("1.5");
    getByText("m");
    fireEvent.click(getByText("▴"));
    expect(onChange).toHaveBeenLastCalledWith(2);
    fireEvent.click(getByText("▾"));
    expect(onChange).toHaveBeenLastCalledWith(1.5);
    const label = getByText("Pos X");
    expect(label.style.cursor).toBe("ew-resize");
    fireEvent.mouseDown(label, { clientX: 100 });
    fireEvent.mouseMove(window, { clientX: 104 });
    expect(onChange).toHaveBeenLastCalledWith(3.5);
    fireEvent.mouseUp(window);
    fireEvent.mouseMove(window, { clientX: 200 });
    expect(onChange).toHaveBeenLastCalledWith(3.5);
  });

  test("mixed shows an em dash and does not scrub", () => {
    const onChange = vi.fn();
    const { getByText } = render(() => <PropertyRow label="Rot" mixed value={2} onChange={onChange} />);
    getByText("—");
    const label = getByText("Rot");
    expect(label.style.cursor).toBe("default");
    fireEvent.mouseDown(label, { clientX: 0 });
    fireEvent.mouseMove(window, { clientX: 50 });
    expect(onChange).not.toHaveBeenCalled();
  });

  test("children replace the numeric well and are created once", () => {
    let made = 0;
    const Ctl = () => {
      made++;
      return <span>custom</span>;
    };
    const { getByText, queryByText } = render(() => (
      <PropertyRow label="Mat">
        <Ctl />
      </PropertyRow>
    ));
    getByText("custom");
    expect(queryByText("▴")).toBeNull();
    expect(made).toBe(1);
  });
});

describe("Inspector", () => {
  test("single selection shows the name and path; Apply and Revert gate on dirty", () => {
    const onApply = vi.fn();
    const onRevert = vi.fn();
    const [dirty, setDirty] = createSignal(false);
    const { getByText } = render(() => (
      <Inspector name="Crate_04" path="/world/props" dirty={dirty()} onApply={onApply} onRevert={onRevert} />
    ));
    getByText("Crate_04");
    getByText("/world/props");
    getByText("live");
    fireEvent.click(getByText("Apply"));
    expect(onApply).not.toHaveBeenCalled();
    setDirty(true);
    getByText("Edited");
    fireEvent.click(getByText("Apply"));
    fireEvent.click(getByText("Revert"));
    expect(onApply).toHaveBeenCalledTimes(1);
    expect(onRevert).toHaveBeenCalledTimes(1);
  });

  test("multi selection shows the count and an em dash for the name", () => {
    const { getByText, queryByText } = render(() => (
      <Inspector selection="multi" count={4} name="Crate_04" path="/world/props" />
    ));
    getByText("4 objects");
    getByText("—");
    expect(queryByText("Crate_04")).toBeNull();
    expect(queryByText("/world/props")).toBeNull();
  });

  test("no selection shows the empty state and disables Delete", () => {
    const onDelete = vi.fn();
    const { getByText } = render(() => <Inspector selection="none" onDelete={onDelete} />);
    getByText("Nothing selected");
    fireEvent.click(getByText("Delete"));
    expect(onDelete).not.toHaveBeenCalled();
  });

  test("footer keys are focusable only when their handler is passed", () => {
    const { getByText } = render(() => <Inspector dirty onApply={() => {}} />);
    const plinth = (t: string) => getByText(t).parentElement as HTMLElement;
    expect(plinth("Apply")).toHaveAttribute("tabindex", "0");
    expect(plinth("Revert")).not.toHaveAttribute("tabindex");
    expect(plinth("Delete")).not.toHaveAttribute("tabindex");
  });
});
