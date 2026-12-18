import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { SplitButton } from "./SplitButton.tsx";

const methods = ["Squash and merge", "Rebase and merge", "Create a merge commit"];

function setup(extra: { disabled?: boolean; menuDisabled?: boolean; empty?: boolean } = {}) {
  const onClick = vi.fn();
  const [method, setMethod] = createSignal(methods[0]);
  const onSelect = vi.fn(setMethod);
  // Out of the JSX: Solid compiles a conditional prop into a memo per read,
  // and the keys read their props in event handlers, outside any owner.
  const items = () => (extra.empty ? [] : methods.map((label) => ({ label, radio: label === method() })));
  const utils = render(() => (
    <div>
      <SplitButton
        variant="primary"
        menuTitle="merge method"
        onClick={onClick}
        onSelect={onSelect}
        disabled={extra.disabled}
        menuDisabled={extra.menuDisabled}
        items={items()}
      >
        {method()}
      </SplitButton>
      <p>outside</p>
    </div>
  ));
  const more = () => utils.getByTitle("More options");
  return { ...utils, onClick, onSelect, more, method };
}

describe("SplitButton", () => {
  test("the main half runs the action", () => {
    const { getByText, onClick, queryByText } = setup();
    fireEvent.click(getByText(methods[0]));
    expect(onClick).toHaveBeenCalledTimes(1);
    expect(queryByText("merge method")).toBeNull();
  });

  test("▾ opens the menu and stays held; a pick closes it and reports the label", () => {
    const { more, getByText, queryByText, onSelect, method } = setup();
    fireEvent.click(more());
    expect(more()).toHaveAttribute("aria-pressed", "true");
    expect(getByText("merge method")).toBeInTheDocument();
    fireEvent.click(getByText("Rebase and merge"));
    expect(onSelect).toHaveBeenCalledWith("Rebase and merge");
    expect(queryByText("merge method")).toBeNull();
    expect(more()).not.toHaveAttribute("aria-pressed");
    expect(method()).toBe("Rebase and merge");
  });

  test("▾ again, Escape, or a press outside closes it; a press inside does not", () => {
    const { more, getByText, queryByText } = setup();
    fireEvent.click(more());
    fireEvent.click(more());
    expect(queryByText("merge method")).toBeNull();
    fireEvent.click(more());
    fireEvent.keyDown(window, { key: "Escape" });
    expect(queryByText("merge method")).toBeNull();
    fireEvent.click(more());
    fireEvent.mouseDown(getByText("merge method"));
    expect(getByText("merge method")).toBeInTheDocument();
    fireEvent.mouseDown(getByText("outside"));
    expect(queryByText("merge method")).toBeNull();
  });

  test("disabled turns off both halves; menuDisabled or no items only the ▾", () => {
    const off = setup({ disabled: true });
    expect(off.more()).toHaveAttribute("aria-disabled", "true");
    fireEvent.click(off.getByText(methods[0]));
    expect(off.onClick).not.toHaveBeenCalled();
    off.unmount();

    for (const extra of [{ menuDisabled: true }, { empty: true }]) {
      const s = setup(extra);
      expect(s.more()).toHaveAttribute("aria-disabled", "true");
      fireEvent.click(s.more());
      expect(s.queryByText("merge method")).toBeNull();
      fireEvent.click(s.getByText(methods[0]));
      expect(s.onClick).toHaveBeenCalledTimes(1);
      s.unmount();
    }
  });

  test("align picks the edge the menu lines up with", () => {
    const { more, getByText } = setup();
    fireEvent.click(more());
    const holder = getByText("merge method").parentElement?.parentElement as HTMLElement;
    expect(holder.style.right).toBe("0px");
    expect(holder.style.left).toBe("");
  });
});
