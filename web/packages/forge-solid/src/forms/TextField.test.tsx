import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { FieldLabel } from "./FieldLabel.tsx";
import { TagInput } from "./TagInput.tsx";
import { TextArea } from "./TextArea.tsx";
import { TextField } from "./TextField.tsx";

const type = (el: HTMLInputElement | HTMLTextAreaElement, value: string) => fireEvent.input(el, { target: { value } });

describe("FieldLabel", () => {
  test("the readout shows only when there is one, 0 included", () => {
    const { container } = render(() => (
      <>
        <FieldLabel>Name</FieldLabel>
        <FieldLabel value={0}>Count</FieldLabel>
      </>
    ));
    const [bare, counted] = Array.from(container.children);
    expect(bare.children).toHaveLength(1);
    expect(counted.children).toHaveLength(2);
    expect(counted.lastElementChild?.textContent).toBe("0");
  });
});

describe("TextField", () => {
  test("controlled: shows the owner's value, also when the owner keeps it", () => {
    const [name, setName] = createSignal("Bridge_A");
    const onChange = vi.fn(setName);
    const kept = vi.fn();
    const { getByLabelText } = render(() => (
      <>
        <TextField label="Name" value={name()} onChange={onChange} />
        <TextField label="Locked" value="fixed" onChange={kept} />
      </>
    ));
    const input = getByLabelText("Name") as HTMLInputElement;
    expect(input.value).toBe("Bridge_A");
    type(input, "Bridge_B");
    expect(onChange).toHaveBeenLastCalledWith("Bridge_B");
    expect(input.value).toBe("Bridge_B");
    const locked = getByLabelText("Locked") as HTMLInputElement;
    type(locked, "fixedX");
    expect(kept).toHaveBeenLastCalledWith("fixedX");
    expect(locked.value).toBe("fixed");
  });

  test("uncontrolled: starts at defaultValue and keeps what is typed", () => {
    const onChange = vi.fn();
    const { getByRole } = render(() => <TextField defaultValue="start" onChange={onChange} />);
    const input = getByRole("textbox") as HTMLInputElement;
    expect(input.value).toBe("start");
    type(input, "typed");
    expect(input.value).toBe("typed");
    expect(onChange).toHaveBeenLastCalledWith("typed");
  });

  test("error shows under the well and draws the danger ring; focus draws the accent", () => {
    const { getByRole, getByText } = render(() => <TextField value="Bridge_A" error="Name must be unique" />);
    const input = getByRole("textbox") as HTMLInputElement;
    expect(getByText("Name must be unique")).toBeInTheDocument();
    expect(input.getAttribute("style")).toContain("var(--danger-ring-edge)");
    const ok = render(() => <TextField value="x" />).getByRole("textbox");
    fireEvent.focus(ok);
    expect(ok.getAttribute("style")).toContain("var(--well-focus-ring)");
    fireEvent.blur(ok);
    expect(ok.getAttribute("style")).toContain("var(--well-inset)");
  });

  test("mono and disabled", () => {
    const { getByRole } = render(() => <TextField value="0xff" mono disabled />);
    const input = getByRole("textbox") as HTMLInputElement;
    expect(input).toBeDisabled();
    expect(input.style.fontFamily).toBe("var(--font-mono)");
    expect(input.style.opacity).toBe("0.5");
  });
});

describe("TextArea", () => {
  test("three rows by default; controlled like TextField", () => {
    const kept = vi.fn();
    const { getByLabelText } = render(() => <TextArea label="Notes" value="fixed" onChange={kept} />);
    const area = getByLabelText("Notes") as HTMLTextAreaElement;
    expect(area.rows).toBe(3);
    type(area, "changed");
    expect(kept).toHaveBeenLastCalledWith("changed");
    expect(area.value).toBe("fixed");
  });
});

describe("TagInput", () => {
  function setup(initial: string[]) {
    const [tags, setTags] = createSignal(initial);
    const onChange = vi.fn(setTags);
    const utils = render(() => <TagInput tags={tags()} onChange={onChange} />);
    const input = utils.getByPlaceholderText("Add tag…") as HTMLInputElement;
    return { ...utils, onChange, input, tags };
  }

  test("Enter adds the trimmed draft and clears it; a blank draft adds nothing", () => {
    const { input, tags, onChange } = setup(["static"]);
    type(input, "  collider ");
    fireEvent.keyDown(input, { key: "Enter" });
    expect(tags()).toEqual(["static", "collider"]);
    expect(input.value).toBe("");
    type(input, "   ");
    fireEvent.keyDown(input, { key: "Enter" });
    expect(onChange).toHaveBeenCalledTimes(1);
  });

  test("Backspace in an empty draft removes the last tag; × removes that one", () => {
    const { input, tags, getAllByText } = setup(["a", "b", "a"]);
    type(input, "x");
    fireEvent.keyDown(input, { key: "Backspace" });
    expect(tags()).toEqual(["a", "b", "a"]);
    type(input, "");
    fireEvent.keyDown(input, { key: "Backspace" });
    expect(tags()).toEqual(["a", "b"]);
    fireEvent.click(getAllByText("×")[0]);
    expect(tags()).toEqual(["b"]);
  });
});
