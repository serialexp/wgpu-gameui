import { fireEvent, render } from "@solidjs/testing-library";
import { describe, expect, test, vi } from "vitest";
import { type MenuItem, MenuSheet } from "./MenuSheet.tsx";

const items: MenuItem[] = [
  { label: "Cut", shortcut: "Ctrl X" },
  { label: "Paste", disabled: true, reason: "Clipboard is empty" },
  { separator: true },
  { label: "Grid", checked: true },
  { label: "Export as", submenu: [{ label: "PNG" }, { label: "SVG" }] },
  { label: "Delete", danger: true },
];

const row = (label: string, getByText: (t: string) => HTMLElement) =>
  getByText(label).parentElement as HTMLElement;

describe("MenuSheet", () => {
  test("an enabled row fires its label; a disabled row never fires and says why", () => {
    const onSelect = vi.fn();
    const { getByText } = render(() => <MenuSheet items={items} onSelect={onSelect} />);
    fireEvent.click(getByText("Cut"));
    expect(onSelect).toHaveBeenCalledWith("Cut");
    fireEvent.click(getByText("Paste"));
    expect(onSelect).toHaveBeenCalledTimes(1);
    expect(row("Paste", getByText).parentElement).toHaveAttribute("title", "Clipboard is empty");
  });

  test("hover lights a row; a disabled row never lights", () => {
    const { getByText } = render(() => <MenuSheet items={items} />);
    const cut = row("Cut", getByText);
    fireEvent.mouseEnter(cut.parentElement as HTMLElement);
    expect(cut.style.background).toBe("var(--accent)");
    fireEvent.mouseLeave(cut.parentElement as HTMLElement);
    expect(cut.style.background).not.toBe("var(--accent)");
    const paste = row("Paste", getByText);
    fireEvent.mouseEnter(paste.parentElement as HTMLElement);
    expect(paste.style.background).not.toBe("var(--accent)");
  });

  test("ticks, shortcuts and the submenu arrow", () => {
    const { getByText } = render(() => <MenuSheet items={items} title="edit" />);
    expect(getByText("edit")).toBeInTheDocument();
    expect(row("Grid", getByText).firstElementChild?.textContent).toBe("✓");
    expect(getByText("Ctrl X")).toBeInTheDocument();
    expect(row("Export as", getByText).lastElementChild?.textContent).toBe("▸");
  });

  test("a submenu opens on hover, its row doesn't fire, its items do", () => {
    const onSelect = vi.fn();
    const { getByText, queryByText } = render(() => <MenuSheet items={items} onSelect={onSelect} />);
    expect(queryByText("PNG")).toBeNull();
    const parent = row("Export as", getByText);
    fireEvent.click(parent);
    expect(onSelect).not.toHaveBeenCalled();
    fireEvent.mouseEnter(parent.parentElement as HTMLElement);
    fireEvent.click(getByText("SVG"));
    expect(onSelect).toHaveBeenCalledWith("SVG");
    // Leaving a row with a submenu keeps it open (the pointer is on its way in).
    fireEvent.mouseLeave(parent.parentElement as HTMLElement);
    expect(getByText("PNG")).toBeInTheDocument();
    fireEvent.mouseEnter(row("Cut", getByText).parentElement as HTMLElement);
    expect(queryByText("PNG")).toBeNull();
  });

  test("a press on the sheet stops at the sheet, before document listeners", () => {
    const outside = vi.fn();
    document.addEventListener("mousedown", outside);
    try {
      const { getByText } = render(() => <MenuSheet items={items} />);
      fireEvent.mouseDown(getByText("Cut"));
      expect(outside).not.toHaveBeenCalled();
      fireEvent.mouseDown(document.body);
      expect(outside).toHaveBeenCalledTimes(1);
    } finally {
      document.removeEventListener("mousedown", outside);
    }
  });
});
