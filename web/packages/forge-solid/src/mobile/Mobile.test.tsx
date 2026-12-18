import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { AppBar } from "./AppBar.tsx";
import { ChipRail } from "./ChipRail.tsx";
import { Composer, fmtTokens } from "./Composer.tsx";
import { FormField } from "./FormField.tsx";
import { ListRow } from "./ListRow.tsx";
import { ListSection } from "./ListSection.tsx";
import { QuotaRow, quotaHeat } from "./QuotaRow.tsx";
import { SaveBar } from "./SaveBar.tsx";
import { SplitView } from "./SplitView.tsx";
import { TabBar } from "./TabBar.tsx";
import { TouchSheet } from "./TouchSheet.tsx";

describe("AppBar", () => {
  test("cells are labelled buttons that act on click, Enter and Space, and sink while pressed", () => {
    const onClick = vi.fn();
    const { getByRole } = render(() => (
      <AppBar title="Sessions" trailing={[{ id: "n", glyph: "plus", label: "New", tone: "accent", onClick }]} />
    ));
    const cell = getByRole("button", { name: "New" });
    fireEvent.click(cell);
    fireEvent.keyDown(cell, { key: "Enter" });
    fireEvent.keyDown(cell, { key: " " });
    expect(onClick).toHaveBeenCalledTimes(3);
    expect(cell.style.color).toBe("var(--accent-tick)");
    expect(cell.style.paddingTop).toBe("0px");
    fireEvent.pointerDown(cell);
    expect(cell.style.paddingTop).toBe("1px");
    fireEvent.pointerLeave(cell);
    expect(cell.style.paddingTop).toBe("0px");
  });

  test("both side columns take the wider side's width, so the title stays centred", () => {
    const { getByText } = render(() => (
      <AppBar
        title="Fix gizmo"
        subtitle="studio-mbp"
        leading={[{ id: "b", glyph: "‹", label: "Back" }]}
        trailing={[
          { id: "s", glyph: "■", label: "Stop", tone: "danger" },
          { id: "o", glyph: "⋯", label: "More" },
        ]}
      />
    ));
    const row = getByText("Fix gizmo").closest("div")?.parentElement?.parentElement as HTMLElement;
    const [left, , right] = [...row.children] as HTMLElement[];
    expect(left.style.width).toBe("96px");
    expect(right.style.width).toBe("96px");
    getByText("studio-mbp");
  });

  test("safeTop adds an inset strip above the bar", () => {
    const { container } = render(() => <AppBar title="x" safeTop={47} />);
    expect(((container.firstElementChild as HTMLElement).firstElementChild as HTMLElement).style.height).toBe("47px");
  });
});

describe("ChipRail", () => {
  const items = [
    { id: "a", label: "Alpha", figure: 3 },
    { id: "b", label: "Beta", swatch: "red" },
    { id: "c", label: "Gamma" },
  ];
  const pressed = (c: HTMLElement) =>
    [...c.querySelectorAll('[role="button"]')].map((b) => b.getAttribute("aria-pressed") === "true");

  test("multi: All is on with nothing picked; picks add and remove; picking every item collapses to All", () => {
    const [value, setValue] = createSignal<string[]>([]);
    const onChange = vi.fn((v: string[]) => setValue(v));
    const { container, getByText } = render(() => <ChipRail items={items} value={value()} onChange={onChange} />);
    expect(pressed(container)).toEqual([true, false, false, false]);
    fireEvent.click(getByText("Alpha"));
    expect(onChange).toHaveBeenLastCalledWith(["a"]);
    fireEvent.click(getByText("Beta"));
    expect(pressed(container)).toEqual([false, true, true, false]);
    fireEvent.click(getByText("Gamma"));
    expect(onChange).toHaveBeenLastCalledWith([]);
    expect(pressed(container)).toEqual([true, false, false, false]);
    setValue(["a", "b"]);
    fireEvent.click(getByText("Alpha"));
    expect(onChange).toHaveBeenLastCalledWith(["b"]);
    fireEvent.click(getByText("All"));
    expect(onChange).toHaveBeenLastCalledWith([]);
  });

  test("single: a pick is the value, unpicking goes back to All (null)", () => {
    const onChange = vi.fn();
    const { getByText } = render(() => <ChipRail items={items} multi={false} value="a" onChange={onChange} />);
    fireEvent.click(getByText("Beta"));
    expect(onChange).toHaveBeenLastCalledWith("b");
    fireEvent.click(getByText("Alpha"));
    expect(onChange).toHaveBeenLastCalledWith(null);
  });

  test("all={false} drops the All chip; figures and swatches draw", () => {
    const { container, queryByText, getByText } = render(() => <ChipRail items={items} all={false} />);
    expect(queryByText("All")).toBeNull();
    expect(container.querySelectorAll('[role="button"]')).toHaveLength(3);
    expect(getByText("3").style.fontFamily).toBe("var(--font-mono)");
  });
});

describe("Composer", () => {
  test("Send is disabled while empty and sends on its key or Ctrl/⌘+Enter", () => {
    const [value, setValue] = createSignal("");
    const onSend = vi.fn();
    const { getByTitle, container } = render(() => <Composer value={value()} onChange={setValue} onSend={onSend} />);
    const ta = container.querySelector("textarea") as HTMLTextAreaElement;
    fireEvent.keyDown(ta, { key: "Enter", ctrlKey: true });
    expect(onSend).not.toHaveBeenCalled();
    fireEvent.input(ta, { target: { value: "hello" } });
    expect(value()).toBe("hello");
    fireEvent.keyDown(ta, { key: "Enter" });
    expect(onSend).not.toHaveBeenCalled();
    fireEvent.keyDown(ta, { key: "Enter", metaKey: true });
    expect(onSend).toHaveBeenLastCalledWith("hello");
    fireEvent.click(getByTitle("Send"));
    expect(onSend).toHaveBeenCalledTimes(2);
  });

  test("controlled: text the owner doesn't take is put back", () => {
    const { container } = render(() => <Composer value="kept" />);
    const ta = container.querySelector("textarea") as HTMLTextAreaElement;
    fireEvent.input(ta, { target: { value: "typed" } });
    expect(ta.value).toBe("kept");
  });

  test("running: Stop takes the slot, Send shows only with text; status line says Running", () => {
    const onStop = vi.fn();
    const [value, setValue] = createSignal("");
    const { getByTitle, queryByTitle, getByText } = render(() => (
      <Composer value={value()} running onStop={onStop} />
    ));
    fireEvent.click(getByTitle("Stop turn"));
    expect(onStop).toHaveBeenCalledTimes(1);
    expect(queryByTitle("Send")).toBeNull();
    setValue("more");
    getByTitle("Send");
    getByText("Running");
  });

  test("offline disables Send and says so", () => {
    const onSend = vi.fn();
    const { getByTitle, getByText } = render(() => <Composer value="hi" offline onSend={onSend} />);
    fireEvent.click(getByTitle("Offline — can't send"));
    expect(onSend).not.toHaveBeenCalled();
    getByText("Offline — reconnecting");
  });

  test("the context meter fills, turns warn at 80%, and taps through to onContext", () => {
    const onContext = vi.fn();
    const [used, setUsed] = createSignal(50_000);
    const { getByTitle, getByText, container } = render(() => (
      <Composer context={{ used: used(), max: 200_000 }} onContext={onContext} />
    ));
    const fill = container.querySelector("[data-context-fill]") as HTMLElement;
    expect(fill.style.width).toBe("25%");
    expect(fill.style.background).toBe("var(--ink-icon)");
    getByText("50k");
    getByText("/ 200k");
    setUsed(170_000);
    expect(fill.getAttribute("style")).toContain("hue-warn");
    fireEvent.click(getByTitle("Context — tap to compact"));
    expect(onContext).toHaveBeenCalledTimes(1);
  });

  test("fmtTokens", () => {
    expect([950, 1_000, 12_400, 1_250_000].map(fmtTokens)).toEqual(["950", "1k", "12k", "1.3M"]);
  });
});

describe("FormField", () => {
  test("stacked: label, control, help, in that order; error replaces help", () => {
    const [error, setError] = createSignal<string | undefined>();
    const { container, getByText, queryByText } = render(() => (
      <FormField label="Name" help="Shown in the session list" error={error()} readout="12/40">
        <input data-control="" />
      </FormField>
    ));
    const root = container.firstElementChild as HTMLElement;
    expect(root.style.flexDirection).toBe("column");
    const kids = [...root.children] as HTMLElement[];
    expect(kids[0].textContent).toBe("Name12/40");
    expect(kids[1].querySelector("[data-control]")).not.toBeNull();
    expect(kids[2].textContent).toBe("Shown in the session list");
    setError("Required");
    expect(queryByText("Shown in the session list")).toBeNull();
    getByText("Required");
  });

  test("inline: label and help on the left, the control on the right", () => {
    const { container } = render(() => (
      <FormField inline label="Autosave" help="Every minute">
        <span data-control="" />
      </FormField>
    ));
    const root = container.firstElementChild as HTMLElement;
    expect(root.style.flexDirection).toBe("row");
    const [left, right] = [...root.children] as HTMLElement[];
    expect(left.textContent).toBe("AutosaveEvery minute");
    expect(right.querySelector("[data-control]")).not.toBeNull();
  });
});

describe("ListRow", () => {
  test("a clickable row is a button that acts on click and Enter; disabled or plain rows aren't", () => {
    const onClick = vi.fn();
    const [disabled, setDisabled] = createSignal(false);
    const { getByRole, queryByRole, getByText } = render(() => (
      <ListRow title="Gothab runner costs" disabled={disabled()} onClick={onClick} />
    ));
    const row = getByRole("button", { name: /Gothab/ });
    fireEvent.click(row);
    fireEvent.keyDown(row, { key: "Enter" });
    expect(onClick).toHaveBeenCalledTimes(2);
    fireEvent.pointerDown(row);
    expect(row.style.background).toBe("rgba(0, 0, 0, 0.28)");
    fireEvent.pointerUp(row);
    setDisabled(true);
    expect(queryByRole("button")).toBeNull();
    fireEvent.click(getByText("Gothab runner costs"));
    expect(onClick).toHaveBeenCalledTimes(2);
  });

  test("a subtitle makes it 60pt and semibold; height overrides", () => {
    const { getByText } = render(() => (
      <>
        <ListRow title="One" />
        <ListRow title="Two" subtitle="@wise-falcon" />
        <ListRow title="Three" height={52} />
      </>
    ));
    const row = (t: string) => getByText(t).closest("[style*='min-height']") as HTMLElement;
    expect(row("One").style.minHeight).toBe("44px");
    expect(row("Two").style.minHeight).toBe("60px");
    expect(getByText("Two").style.fontWeight).toBe("600");
    expect(row("Three").style.minHeight).toBe("52px");
  });

  test("trailing chevron and check draw their glyphs; status={null} keeps the column", () => {
    const { container } = render(() => (
      <>
        <ListRow title="a" trailing="chevron" status={null} />
        <ListRow title="b" trailing="check" />
        <ListRow title="c" leading="folder-open" />
      </>
    ));
    const rows = [...container.children] as HTMLElement[];
    expect(rows[0].querySelector("i")?.className).toBe("ph ph-caret-right");
    expect((rows[0].firstElementChild as HTMLElement).style.width).toBe("10px");
    expect(rows[1].querySelector("i")?.className).toBe("ph ph-check");
    expect((rows[1].firstElementChild as HTMLElement).style.width).not.toBe("10px");
    expect(rows[2].querySelector("i")?.className).toBe("ph ph-folder-open");
  });

  test("meta tones", () => {
    const { getByText } = render(() => (
      <>
        <ListRow title="a" meta="needs you" metaTone="warn" />
        <ListRow title="b" meta="3h" />
      </>
    ));
    expect(getByText("needs you").getAttribute("style")).toContain("--warn-text");
    expect(getByText("3h").style.color).toBe("var(--ink-caption)");
  });
});

describe("ListSection", () => {
  test("bar: sticky opaque header with caption and count; the fold row toggles", () => {
    const [open, setOpen] = createSignal(false);
    const onToggle = vi.fn(() => setOpen(!open()));
    const { getByText, getByRole } = render(() => (
      <ListSection title="gothab" caption="~/Projects/gothab" count={3} fold={{ count: 4, open: open(), onToggle }}>
        <ListRow title="row" />
      </ListSection>
    ));
    const head = getByText("gothab").parentElement as HTMLElement;
    expect(head.style.position).toBe("sticky");
    expect(head.style.background).toBe("var(--surface-dock-header-opaque)");
    getByText("~/Projects/gothab");
    getByText("3");
    const fold = getByRole("button", { name: /4 older/ });
    expect(fold.getAttribute("aria-expanded")).toBe("false");
    fireEvent.click(fold);
    expect(onToggle).toHaveBeenCalledTimes(1);
    expect(fold.textContent).toBe("▾Hide older");
    fireEvent.keyDown(fold, { key: " " });
    expect(fold.textContent).toBe("▸4 older");
  });

  test("no fold row at count 0; caption variant; sticky={false}", () => {
    const { queryByRole, getByText } = render(() => (
      <>
        <ListSection title="Provider" variant="caption" caption="tap to start" fold={{ count: 0 }} />
        <ListSection title="Flat" sticky={false} />
      </>
    ));
    expect(queryByRole("button")).toBeNull();
    expect((getByText("Provider").parentElement as HTMLElement).style.height).toBe("28px");
    getByText("tap to start");
    expect((getByText("Flat").parentElement as HTMLElement).style.position).toBe("relative");
  });
});

describe("QuotaRow", () => {
  test("quotaHeat: warn at 80% or more than 25pt ahead of pace, bad at 95%", () => {
    expect(quotaHeat(0.5)).toBeNull();
    expect(quotaHeat(0.8)).toBe("warn");
    expect(quotaHeat(0.5, 0.2)).toBe("warn");
    expect(quotaHeat(0.5, 0.3)).toBeNull();
    expect(quotaHeat(0.95, 0.99)).toBe("bad");
    expect(quotaHeat(1.4)).toBe("bad");
  });

  test("meter value, clamped fill, pace tick and caption", () => {
    const { getByRole, getByText, getByTitle } = render(() => (
      <QuotaRow label="5-hour" used={1.2} pace={0.4} caption="resets in 1d 13h" />
    ));
    const meter = getByRole("meter");
    expect(meter.getAttribute("aria-valuenow")).toBe("100");
    expect((meter.firstElementChild as HTMLElement).style.width).toBe("100%");
    getByTitle("Window 40% elapsed");
    getByText("100%");
    getByText("resets in 1d 13h");
  });

  test("format and an empty track", () => {
    const { getByText, getByRole } = render(() => (
      <QuotaRow label="Weekly" used={0} format={(v) => `${(v * 10).toFixed(1)} / 10`} />
    ));
    getByText("0.0 / 10");
    expect((getByRole("meter").firstElementChild as HTMLElement).style.minWidth).toBe("0px");
  });
});

describe("SaveBar", () => {
  test("absent while clean; Revert and Save while dirty; saving disables Save", () => {
    const onSave = vi.fn();
    const onRevert = vi.fn();
    const [dirty, setDirty] = createSignal(false);
    const [saving, setSaving] = createSignal(false);
    const { queryByRole, getByRole, getByText } = render(() => (
      <SaveBar dirty={dirty()} saving={saving()} message="3 changes" onSave={onSave} onRevert={onRevert} />
    ));
    expect(queryByRole("region")).toBeNull();
    setDirty(true);
    getByRole("region", { name: "Unsaved changes" });
    getByText("3 changes");
    fireEvent.click(getByText("Revert"));
    fireEvent.click(getByText("Save"));
    expect([onRevert.mock.calls.length, onSave.mock.calls.length]).toEqual([1, 1]);
    setSaving(true);
    fireEvent.click(getByText("Saving…"));
    expect(onSave).toHaveBeenCalledTimes(1);
  });
});

describe("SplitView", () => {
  test("side by side before any measurement (upstream's 1024 start), with empty when no detail", () => {
    const [detail, setDetail] = createSignal(false);
    const { container, getByText, queryByText } = render(() => (
      <SplitView master={<span>list</span>} detail={detail() ? <span>detail</span> : undefined} empty={<span>none</span>} />
    ));
    expect((container.firstElementChild as HTMLElement).dataset.split).toBe("side");
    getByText("list");
    getByText("none");
    setDetail(true);
    getByText("detail");
    expect(queryByText("none")).toBeNull();
  });
});

describe("TabBar", () => {
  const tabs = [
    { id: "s", label: "Sessions", glyph: "rows", badge: 2 },
    { id: "u", label: "Usage", glyph: "gauge" },
    { id: "g", label: "Settings", glyph: "gear-six" },
  ];

  test("tabs pick on click, Enter and Space; the active one is selected and the only Tab stop", () => {
    const [value, setValue] = createSignal("s");
    const onChange = vi.fn((id: string) => setValue(id));
    const { getByRole, getAllByRole, getByText } = render(() => (
      <TabBar tabs={tabs} value={value()} onChange={onChange} safeBottom={20} />
    ));
    expect(getAllByRole("tab").map((t) => t.tabIndex)).toEqual([0, -1, -1]);
    fireEvent.click(getByRole("tab", { name: "Usage" }));
    expect(onChange).toHaveBeenLastCalledWith("u");
    expect(getByRole("tab", { selected: true }).getAttribute("aria-label")).toBe("Usage");
    fireEvent.keyDown(getByRole("tab", { name: "Settings" }), { key: "Enter" });
    expect(value()).toBe("g");
    getByText("2");
  });

  test("rail: a vertical tablist of fixed-height keys", () => {
    const { getByRole, getAllByRole } = render(() => <TabBar tabs={tabs} value="u" orientation="rail" safeTop={20} />);
    expect(getByRole("tablist").getAttribute("aria-orientation")).toBe("vertical");
    expect(getAllByRole("tab")[0].style.height).toBe("64px");
  });
});

describe("TouchSheet", () => {
  test("closed renders nothing; open has a labelled dialog with a Close cell", () => {
    const onClose = vi.fn();
    const [open, setOpen] = createSignal(false);
    const { queryByRole, getByRole } = render(() => (
      <TouchSheet open={open()} title="New conversation" onClose={onClose}>
        <ListRow title="row" />
      </TouchSheet>
    ));
    expect(queryByRole("dialog")).toBeNull();
    setOpen(true);
    getByRole("dialog");
    fireEvent.click(getByRole("button", { name: "Close" }));
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  test("the scrim closes; a press inside the sheet doesn't", () => {
    const onClose = vi.fn();
    const { getByRole, getByText } = render(() => (
      <TouchSheet title="t" onClose={onClose}>
        <span>inside</span>
      </TouchSheet>
    ));
    fireEvent.click(getByText("inside"));
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.click(getByRole("dialog").parentElement as HTMLElement);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  test("Escape closes, or goes back on a pushed step; the listener goes with the sheet", () => {
    const onClose = vi.fn();
    const onBack = vi.fn();
    const [step, setStep] = createSignal(false);
    const [open, setOpen] = createSignal(true);
    const { getByRole } = render(() => (
      <TouchSheet open={open()} title="t" onClose={onClose} onBack={step() ? onBack : undefined} />
    ));
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onClose).toHaveBeenCalledTimes(1);
    setStep(true);
    getByRole("button", { name: "Back" });
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onBack).toHaveBeenCalledTimes(1);
    setOpen(false);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onBack).toHaveBeenCalledTimes(1);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  test("bottom has a grabber; form doesn't; contained is absolute", () => {
    const [layout, setLayout] = createSignal<"bottom" | "form">("bottom");
    const { container, getByRole } = render(() => (
      <TouchSheet title="t" layout={layout()} contained trailing={[{ id: "r", glyph: "arrow-clockwise", label: "Reload" }]} />
    ));
    expect(container.querySelector("[data-grabber]")).not.toBeNull();
    expect((container.firstElementChild as HTMLElement).style.position).toBe("absolute");
    getByRole("button", { name: "Reload" });
    setLayout("form");
    expect(container.querySelector("[data-grabber]")).toBeNull();
  });
});
