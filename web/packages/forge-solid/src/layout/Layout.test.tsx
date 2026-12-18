import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { StatusIcon } from "../feedback/StatusIcon.tsx";
import { Breadcrumb } from "./Breadcrumb.tsx";
import { Group } from "./Group.tsx";
import { Pager, pagerCells } from "./Pager.tsx";
import { Panel } from "./Panel.tsx";
import { Popover } from "./Popover.tsx";
import { SegmentedTabs } from "./SegmentedTabs.tsx";
import { Separator } from "./Separator.tsx";
import { Splitter } from "./Splitter.tsx";

const cells = (page: number, count: number) =>
  pagerCells(page, count).map((c) => (c.gap != null ? `·${c.gap}` : String(c.n)));

describe("pagerCells", () => {
  test("seven pages or fewer show every page", () => {
    expect(cells(3, 5)).toEqual(["1", "2", "3", "4", "5"]);
    expect(cells(1, 7)).toEqual(["1", "2", "3", "4", "5", "6", "7"]);
  });

  test("more pages pin the ends around a window of five; a gap jumps three past the window", () => {
    expect(cells(1, 20)).toEqual(["1", "2", "3", "4", "5", "·8", "20"]);
    expect(cells(10, 20)).toEqual(["1", "·6", "9", "10", "11", "·14", "20"]);
    expect(cells(20, 20)).toEqual(["1", "·13", "16", "17", "18", "19", "20"]);
  });

  test("the strip is the same width wherever the page is", () => {
    for (let page = 1; page <= 40; page++) expect(pagerCells(page, 40)).toHaveLength(7);
  });
});

describe("Pager", () => {
  test("pages, gaps and the step keys call onChange, clamped to 1..count", () => {
    const onChange = vi.fn();
    const { getByText, getAllByText } = render(() => <Pager page={1} count={20} onChange={onChange} />);
    fireEvent.click(getByText("◀"));
    expect(onChange).toHaveBeenLastCalledWith(1);
    fireEvent.click(getByText("▶"));
    expect(onChange).toHaveBeenLastCalledWith(2);
    fireEvent.click(getByText("4"));
    expect(onChange).toHaveBeenLastCalledWith(4);
    fireEvent.click(getAllByText("···")[0]);
    expect(onChange).toHaveBeenLastCalledWith(8);
  });

  test("the current page is held and follows the prop", () => {
    const [page, setPage] = createSignal(3);
    const { getByText } = render(() => <Pager page={page()} count={9} onChange={setPage} />);
    expect(getByText("3").style.fontWeight).toBe("600");
    fireEvent.click(getByText("▶"));
    expect(getByText("4").style.fontWeight).toBe("600");
    expect(getByText("3").style.fontWeight).toBe("400");
  });
});

describe("Breadcrumb", () => {
  test("a crumb reports itself and its index; only the last is emphasised", () => {
    const onSelect = vi.fn();
    const { getByText, getAllByText } = render(() => <Breadcrumb items={["root", "mods", "fire"]} onSelect={onSelect} />);
    fireEvent.click(getByText("mods"));
    expect(onSelect).toHaveBeenCalledWith("mods", 1);
    expect(getByText("fire").style.fontWeight).toBe("500");
    expect(getByText("root").style.fontWeight).toBe("400");
    expect(getAllByText("›")).toHaveLength(2);
  });
});

describe("Group", () => {
  test("the header toggles the body; defaultOpen is read once", () => {
    const [open, setOpen] = createSignal(false);
    const { getByText, queryByText } = render(() => (
      <Group title="Transform" summary="3" defaultOpen={open()}>
        <span>body</span>
      </Group>
    ));
    expect(queryByText("body")).toBeNull();
    expect(getByText("3")).toBeInTheDocument();
    setOpen(true);
    expect(queryByText("body")).toBeNull();
    fireEvent.click(getByText("Transform"));
    expect(getByText("body")).toBeInTheDocument();
    fireEvent.click(getByText("Transform"));
    expect(queryByText("body")).toBeNull();
  });

  test("it starts open by default", () => {
    const { getByText } = render(() => (
      <Group title="Material">
        <span>body</span>
      </Group>
    ));
    expect(getByText("body")).toBeInTheDocument();
  });
});

describe("Panel and Separator", () => {
  test("a panel shows its caption, aside and children", () => {
    const { getByText } = render(() => (
      <Panel title="Scene" aside={<span>aside</span>}>
        <span>child</span>
      </Panel>
    ));
    for (const text of ["Scene", "aside", "child"]) expect(getByText(text)).toBeInTheDocument();
  });

  test("every separator variant renders; a label alone makes it labelled", () => {
    for (const variant of ["rule", "vertical", "groove"] as const) {
      const { container, unmount } = render(() => <Separator variant={variant} />);
      expect(container.firstElementChild).not.toBeNull();
      unmount();
    }
    const { getByText } = render(() => <Separator label="Advanced" />);
    expect(getByText("Advanced")).toBeInTheDocument();
  });
});

describe("SegmentedTabs", () => {
  test("string and object tabs report their id; the active one is held", () => {
    const onChange = vi.fn();
    const { getByText } = render(() => (
      <SegmentedTabs tabs={["Scene", { id: "mat", label: "Material" }]} value="Scene" onChange={onChange} />
    ));
    fireEvent.click(getByText("Material"));
    expect(onChange).toHaveBeenCalledWith("mat");
    expect(getByText("Scene").closest("[aria-pressed]")).toHaveAttribute("aria-pressed", "true");
  });
});

describe("Popover", () => {
  test("the close key calls onClose; without a title there is no header", () => {
    const onClose = vi.fn();
    const { getByText, getByRole } = render(() => (
      <Popover title="Light" onClose={onClose}>
        <span>controls</span>
      </Popover>
    ));
    expect(getByText("Light")).toBeInTheDocument();
    fireEvent.click(getByRole("button"));
    expect(onClose).toHaveBeenCalledTimes(1);
    const bare = render(() => <Popover>x</Popover>);
    expect(bare.queryByRole("button")).toBeNull();
  });
});

describe("Splitter", () => {
  test("moves report only between press and release", () => {
    const onDrag = vi.fn();
    const { container } = render(() => <Splitter onDrag={onDrag} />);
    const track = container.firstElementChild as HTMLElement;
    fireEvent.mouseMove(window, { clientX: 5 });
    expect(onDrag).not.toHaveBeenCalled();
    fireEvent.mouseDown(track);
    fireEvent.mouseMove(window, { clientX: 10 });
    fireEvent.mouseMove(window, { clientX: 20 });
    expect(onDrag).toHaveBeenCalledTimes(2);
    expect(onDrag.mock.calls[1][0].clientX).toBe(20);
    fireEvent.mouseUp(window);
    fireEvent.mouseMove(window, { clientX: 30 });
    expect(onDrag).toHaveBeenCalledTimes(2);
  });

  test("orientation picks the axis and the cursor", () => {
    const { container } = render(() => <Splitter orientation="horizontal" />);
    const track = container.firstElementChild as HTMLElement;
    expect(track.style.cursor).toBe("row-resize");
    expect(track.style.height).toBe("var(--splitter)");
  });
});

describe("StatusIcon", () => {
  test("the tone names it unless a title does", () => {
    const { getByRole, unmount } = render(() => <StatusIcon tone="warn" />);
    expect(getByRole("img")).toHaveAttribute("aria-label", "Warning");
    unmount();
    const titled = render(() => <StatusIcon tone="error" title="Build failed" />);
    expect(titled.getByRole("img")).toHaveAttribute("aria-label", "Build failed");
    expect(titled.getByRole("img")).toHaveAttribute("title", "Build failed");
  });
});
