import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { ComboBox } from "./ComboBox.tsx";
import { Dropdown, normOption } from "./Dropdown.tsx";
import { SearchField } from "./SearchField.tsx";

const shading = ["Standard Lit", "Unlit", { value: "Decal", disabled: true, reason: "Needs a projector" }];

describe("normOption", () => {
  test("strings and label-less objects take their value as label", () => {
    expect(normOption("A")).toEqual({ value: "A", label: "A" });
    expect(normOption({ value: "b", disabled: true })).toEqual({ value: "b", label: "b", disabled: true });
    expect(normOption({ value: "c", label: "C" })).toEqual({ value: "c", label: "C" });
  });
});

describe("Dropdown", () => {
  function setup(initial?: string, mixed = false) {
    const [v, setV] = createSignal(initial);
    const onChange = vi.fn(setV);
    const utils = render(() => (
      <div>
        <Dropdown label="Shading" options={shading} value={v()} mixed={mixed} onChange={onChange} />
        <p>outside</p>
      </div>
    ));
    const trigger = () => utils.getByText("▾").parentElement as HTMLElement;
    const rows = () => utils.queryAllByText("✓").map((t) => t.parentElement as HTMLElement);
    return { ...utils, onChange, v, trigger, rows };
  }

  test("the trigger shows the current label, the placeholder, or Mixed", () => {
    expect(setup("Unlit").trigger().textContent).toBe("Unlit▾");
    expect(setup(undefined).queryAllByText("Select…")).toHaveLength(1);
    expect(setup("Unlit", true).queryAllByText("Mixed")).toHaveLength(1);
  });

  test("a click opens the list with ✓ on the current value; a pick reports it and closes", () => {
    const { trigger, rows, v, getByText } = setup("Unlit");
    expect(rows()).toHaveLength(0);
    fireEvent.click(trigger());
    expect(rows().map((r) => r.textContent)).toEqual(["✓Standard Lit", "✓Unlit", "✓Decal"]);
    const ticks = rows().map((r) => (r.firstElementChild as HTMLElement).style.color);
    expect(ticks).toEqual(["transparent", "var(--accent-tick)", "transparent"]);
    fireEvent.click(getByText("Standard Lit"));
    expect(v()).toBe("Standard Lit");
    expect(rows()).toHaveLength(0);
  });

  test("a disabled row says why and can't be picked", () => {
    const { trigger, rows, onChange, getByText } = setup("Unlit");
    fireEvent.click(trigger());
    const decal = getByText("Decal").parentElement as HTMLElement;
    expect(decal).toHaveAttribute("title", "Needs a projector");
    fireEvent.click(decal);
    expect(onChange).not.toHaveBeenCalled();
    expect(rows()).toHaveLength(3);
  });

  test("a press outside or Escape closes it; a press inside does not", () => {
    const { trigger, rows, getByText } = setup("Unlit");
    fireEvent.click(trigger());
    fireEvent.mouseDown(rows()[0]);
    expect(rows()).toHaveLength(3);
    fireEvent.mouseDown(getByText("outside"));
    expect(rows()).toHaveLength(0);
    fireEvent.click(trigger());
    fireEvent.keyDown(window, { key: "Escape" });
    expect(rows()).toHaveLength(0);
  });
});

describe("ComboBox", () => {
  function setup() {
    const onChange = vi.fn();
    const utils = render(() => (
      <ComboBox options={["Brick_Red", "Brick_Wet", "Concrete", { value: "Marble_Hi", disabled: true }]} onChange={onChange} />
    ));
    const input = utils.getByPlaceholderText("Search…") as HTMLInputElement;
    const list = () => utils.container.firstElementChild?.children[1] as HTMLElement | undefined;
    const rows = () => Array.from(list()?.children ?? []).map((r) => r.textContent);
    return { ...utils, onChange, input, list, rows };
  }

  test("focus opens every option; typing filters and highlights the match", () => {
    const { input, rows, list } = setup();
    expect(list()).toBeUndefined();
    fireEvent.focus(input);
    expect(rows()).toEqual(["Brick_Red", "Brick_Wet", "Concrete", "Marble_Hi"]);
    fireEvent.input(input, { target: { value: "WE" } });
    expect(rows()).toEqual(["Brick_Wet"]);
    const hit = list()?.querySelector("span") as HTMLElement;
    expect(hit.textContent).toBe("We");
    expect(hit.style.color).toBe("var(--accent-match)");
    fireEvent.input(input, { target: { value: "zzz" } });
    expect(list()).toBeUndefined();
  });

  test("a pick fills the field, reports the value and closes; a disabled row can't be picked", () => {
    const { input, rows, getByText, onChange } = setup();
    fireEvent.focus(input);
    fireEvent.mouseDown(getByText("Marble_Hi"));
    expect(onChange).not.toHaveBeenCalled();
    expect(rows()).toHaveLength(4);
    fireEvent.mouseDown(getByText("Concrete"));
    expect(onChange).toHaveBeenCalledWith("Concrete");
    expect(input.value).toBe("Concrete");
    expect(rows()).toHaveLength(0);
  });

  test("blur closes the list", () => {
    const { input, list } = setup();
    fireEvent.focus(input);
    fireEvent.blur(input);
    expect(list()).toBeUndefined();
  });
});

describe("SearchField", () => {
  test("without scopes: a magnifier, 'Filter', and a clear key once there is text", () => {
    const [q, setQ] = createSignal("");
    const onChange = vi.fn(setQ);
    const { getByPlaceholderText, queryByRole, getByRole, container } = render(() => (
      <SearchField value={q()} onChange={onChange} />
    ));
    const input = getByPlaceholderText("Filter") as HTMLInputElement;
    expect(container.querySelector(".ph-magnifying-glass")).not.toBeNull();
    expect(queryByRole("button")).toBeNull();
    fireEvent.input(input, { target: { value: "brick" } });
    expect(q()).toBe("brick");
    fireEvent.click(getByRole("button"));
    expect(q()).toBe("");
    expect(input.value).toBe("");
    expect(queryByRole("button")).toBeNull();
  });

  test("controlled: an owner that keeps its value keeps the field", () => {
    const { getByRole } = render(() => <SearchField value="brick" />);
    const input = getByRole("textbox") as HTMLInputElement;
    fireEvent.input(input, { target: { value: "bricks" } });
    expect(input.value).toBe("brick");
  });

  const scopes = [
    { id: "projects", label: "Projects", hint: "⌘1" },
    { id: "disk", label: "Disk" },
    { id: "web", label: "Web", disabled: true },
  ];

  function scoped() {
    const [scope, setScope] = createSignal("projects");
    const onScope = vi.fn(setScope);
    const utils = render(() => (
      <div>
        <SearchField scopes={scopes} scope={scope()} onScope={onScope} />
        <p>outside</p>
      </div>
    ));
    const key = () => utils.getByTitle("Search in");
    const sheet = () => utils.queryByText("search in")?.parentElement ?? null;
    return { ...utils, scope, onScope, key, sheet };
  }

  test("the scope key names the target and sets the placeholder; it opens the sheet held", () => {
    const { key, sheet, getByPlaceholderText, scope, getByText } = scoped();
    expect(key().textContent).toBe("Projects▾");
    expect(getByPlaceholderText("Search projects…")).toBeInTheDocument();
    fireEvent.click(key());
    expect(sheet()).not.toBeNull();
    expect(key()).toHaveAttribute("aria-pressed", "true");
    fireEvent.click(getByText("Disk"));
    expect(scope()).toBe("disk");
    expect(sheet()).toBeNull();
    expect(key().textContent).toBe("Disk▾");
    expect(getByPlaceholderText("Search disk…")).toBeInTheDocument();
  });

  test("a disabled scope can't be picked; presses on the key or sheet keep it; outside and Escape close", () => {
    const { key, sheet, onScope, getByText } = scoped();
    fireEvent.click(key());
    fireEvent.click(getByText("Web"));
    expect(onScope).not.toHaveBeenCalled();
    fireEvent.mouseDown(getByText("Web"));
    fireEvent.mouseDown(key());
    expect(sheet()).not.toBeNull();
    fireEvent.mouseDown(getByText("outside"));
    expect(sheet()).toBeNull();
    fireEvent.click(key());
    fireEvent.keyDown(window, { key: "Escape" });
    expect(sheet()).toBeNull();
  });
});
