import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { hotkeyGroups } from "../scale.test-util.ts";
import type { SettingsTab } from "../settings/SettingsPanel.tsx";
import { CommandPalette, type PaletteCommand, paletteMatch } from "./CommandPalette.tsx";
import { type HotkeyGroup, HotkeySheet } from "./HotkeySheet.tsx";

const commands: PaletteCommand[] = [
  { id: "save", label: "Save Scene", group: "File", keys: ["Ctrl", "S"], hint: "Write the scene to disk" },
  { id: "export", label: "Export Package…", group: "File" },
  { id: "bake", label: "Bake Lighting", group: "Render", disabled: true, reason: "No lights" },
  { id: "snap", label: "Toggle Grid Snap", group: "View", keywords: ["magnet"] },
];

const options = (c: HTMLElement) =>
  [...c.querySelectorAll('[role="option"]')].map((o) => o.getAttribute("data-cp-id"));
const active = (c: HTMLElement) => c.querySelector('[role="option"][aria-selected="true"]')?.getAttribute("data-cp-id");

describe("paletteMatch", () => {
  const c = (label: string, keywords?: string[]) => ({ id: label, label, keywords });
  test("contiguous beats scattered, word starts beat mid-word, keywords match last", () => {
    const contiguous = paletteMatch(c("Save Scene"), "scene")?.score ?? 0;
    const scattered = paletteMatch(c("Save Scene"), "ssn")?.score ?? 0;
    expect(contiguous).toBeGreaterThan(scattered);
    expect(paletteMatch(c("Rescene"), "scene")?.score ?? 0).toBeLessThan(contiguous);
    expect(paletteMatch(c("Snap", ["magnet"]), "magnet")).toEqual({ score: 100, hits: [] });
    expect(paletteMatch(c("Snap"), "zz")).toBeNull();
    expect(paletteMatch(c("Save Scene"), "sc")?.hits).toEqual([5, 6]);
  });
});

describe("CommandPalette", () => {
  test("groups commands with recent first, and skips disabled rows when moving", () => {
    const { container, getByText } = render(() => <CommandPalette commands={commands} recent={["snap"]} />);
    for (const t of ["recent", "File", "Render"]) getByText(t);
    expect(options(container)).toEqual(["snap", "save", "export", "bake"]);
    const input = container.querySelector("input") as HTMLInputElement;
    expect(active(container)).toBe("snap");
    fireEvent.keyDown(input, { key: "ArrowDown" });
    fireEvent.keyDown(input, { key: "ArrowDown" });
    expect(active(container)).toBe("export");
    fireEvent.keyDown(input, { key: "ArrowDown" });
    expect(active(container)).toBe("export");
    expect(input.getAttribute("aria-activedescendant")).toBe("cp-export");
  });

  test("typing filters by score, tags rows with their group, and highlights the hits", () => {
    const { container, getByText } = render(() => <CommandPalette commands={commands} />);
    const input = container.querySelector("input") as HTMLInputElement;
    fireEvent.input(input, { target: { value: "magnet" } });
    expect(options(container)).toEqual(["snap"]);
    fireEvent.input(input, { target: { value: "sa" } });
    expect(options(container)[0]).toBe("save");
    getByText("File");
    expect(active(container)).toBe("save");
    getByText("Write the scene to disk");
  });

  test("Enter runs the active command and closes; disabled commands never run", () => {
    const onRun = vi.fn();
    const onClose = vi.fn();
    const { container, getByText } = render(() => (
      <CommandPalette commands={commands} onRun={onRun} onClose={onClose} />
    ));
    fireEvent.keyDown(container.querySelector("input") as HTMLInputElement, { key: "Enter" });
    expect(onRun).toHaveBeenCalledWith("save");
    expect(onClose).toHaveBeenCalledTimes(1);
    fireEvent.click(getByText("Bake Lighting"));
    expect(onRun).toHaveBeenCalledTimes(1);
  });

  test("Escape clears the query, then closes", () => {
    const onClose = vi.fn();
    const { container } = render(() => <CommandPalette commands={commands} onClose={onClose} />);
    const input = container.querySelector("input") as HTMLInputElement;
    fireEvent.input(input, { target: { value: "zzz" } });
    fireEvent.keyDown(input, { key: "Escape" });
    expect(input.value).toBe("");
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.keyDown(input, { key: "Escape" });
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  test("a press on the backdrop closes; a press on the sheet doesn't", () => {
    const onClose = vi.fn();
    const { getByRole } = render(() => <CommandPalette commands={commands} onClose={onClose} />);
    const sheet = getByRole("dialog");
    fireEvent.mouseDown(sheet);
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.mouseDown(sheet.parentElement as HTMLElement);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  test("hovering a row makes it active; nothing matching shows the empty state", () => {
    const { container, getByText } = render(() => <CommandPalette commands={commands} />);
    fireEvent.mouseMove(getByText("Toggle Grid Snap"));
    expect(active(container)).toBe("snap");
    fireEvent.input(container.querySelector("input") as HTMLInputElement, { target: { value: "qqq" } });
    getByText("No commands match “qqq”");
  });

  test("closed renders nothing; reopening clears the query and focuses the input", () => {
    const [open, setOpen] = createSignal(true);
    const { container } = render(() => <CommandPalette commands={commands} open={open()} />);
    fireEvent.input(container.querySelector("input") as HTMLInputElement, { target: { value: "bake" } });
    setOpen(false);
    expect(container.querySelector("input")).toBeNull();
    setOpen(true);
    const input = container.querySelector("input") as HTMLInputElement;
    expect(input.value).toBe("");
    expect(document.activeElement).toBe(input);
  });

  test("scale: 10 000 commands mount a bounded window of rows, with set size and position", () => {
    const many: PaletteCommand[] = Array.from({ length: 10_000 }, (_, i) => ({
      id: `c${i}`,
      label: `Command ${i}`,
      group: `Group ${Math.floor(i / 100)}`,
    }));
    const { container } = render(() => <CommandPalette commands={many} />);
    const mounted = container.querySelectorAll('[role="option"]');
    expect(mounted.length).toBeGreaterThan(10);
    expect(mounted.length).toBeLessThan(80);
    expect(mounted[0].getAttribute("aria-setsize")).toBe("10000");
    expect(mounted[0].getAttribute("aria-posinset")).toBe("1");
    expect(mounted[5].getAttribute("aria-posinset")).toBe("6");
  });
});

describe("HotkeySheet", () => {
  const groups: HotkeyGroup[] = [
    {
      title: "File",
      scope: "Keymap",
      items: [
        { id: "save", label: "Save", keys: ["Ctrl", "S"], changed: true },
        { id: "open", label: "Open", keys: ["Ctrl", "O"] },
      ],
    },
    {
      title: "View",
      items: [
        { id: "snap", label: "Snap", keys: ["⇧", "S"] },
        { id: "grid", label: "Grid", keys: ["Control", "S"], hint: "Show the grid" },
        { id: "free", label: "Free Look" },
      ],
    },
  ];
  const rows = (c: HTMLElement) => [...c.querySelectorAll<HTMLElement>("[data-hotkey-row]")];

  test("lists every group; clashes are flagged and counted; unbound reads so", () => {
    const { container, getByText, getAllByText, getByTitle } = render(() => <HotkeySheet groups={groups} />);
    expect(rows(container).length).toBe(5);
    getByText("Keymap");
    getByText("unbound");
    getByText("5");
    // Save and Grid both resolve to Ctrl+S.
    expect(getAllByText("!").length).toBe(2);
    getByText("! 1 clash");
    expect(getByTitle(/^Show the grid/).getAttribute("title")).toBe("Show the grid\nAlso bound to: Save");
    getByTitle("Changed from default");
  });

  test("filters by name, by key (with spaces or +) and by group title; a row that stays isn't rebuilt", () => {
    const { container, getByText } = render(() => <HotkeySheet groups={groups} />);
    const open = rows(container)[1];
    const input = container.querySelector("input") as HTMLInputElement;
    fireEvent.input(input, { target: { value: "ope" } });
    expect(rows(container)).toEqual([open]);
    getByText("1 / 5");
    fireEvent.input(input, { target: { value: "shift s" } });
    expect(rows(container).length).toBe(1);
    fireEvent.input(input, { target: { value: "ctrl+s" } });
    expect(rows(container).length).toBe(2);
    fireEvent.input(input, { target: { value: "view" } });
    expect(rows(container).length).toBe(3);
    expect([...container.querySelectorAll('[role="list"]')].map((g) => g.getAttribute("aria-label"))).toEqual(["View"]);
    fireEvent.input(input, { target: { value: "nothing" } });
    getByText("No shortcuts match “nothing”");
    expect(rows(container).length).toBe(0);
  });

  test("scale: 2 000 bindings mount a bounded window of rows, each placed in its group's whole list", () => {
    const { container, getByText } = render(() => <HotkeySheet groups={hotkeyGroups(2000)} />);
    getByText("2000");
    const mounted = rows(container);
    expect(mounted.length).toBeGreaterThan(30);
    expect(mounted.length).toBeLessThan(130);
    expect(mounted[0].getAttribute("aria-setsize")).toBe("40");
    expect(mounted[5].getAttribute("aria-posinset")).toBe("6");
  });

  test("holding a modifier dims every binding it doesn't unlock", () => {
    const { container } = render(() => <HotkeySheet groups={groups} />);
    fireEvent.keyDown(window, { key: "Shift", shiftKey: true });
    const lit = rows(container).map((r) => r.style.opacity === "1");
    expect(lit).toEqual([false, false, true, false, false]);
    fireEvent.keyUp(window, { key: "Shift" });
    expect(rows(container).every((r) => r.style.opacity === "1")).toBe(true);
  });

  test("Escape clears the filter, then closes, and stops at the sheet", () => {
    const onClose = vi.fn();
    const outer = vi.fn();
    window.addEventListener("keydown", outer);
    const { container, getByRole } = render(() => <HotkeySheet groups={groups} onClose={onClose} />);
    const input = container.querySelector("input") as HTMLInputElement;
    fireEvent.input(input, { target: { value: "save" } });
    fireEvent.keyDown(input, { key: "Escape" });
    expect(input.value).toBe("");
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.keyDown(getByRole("dialog"), { key: "Escape" });
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(outer.mock.calls.filter(([e]) => (e as KeyboardEvent).key === "Escape").length).toBe(0);
    window.removeEventListener("keydown", outer);
  });

  test("with onEdit, rows and the footer key edit", () => {
    const onEdit = vi.fn();
    const { getByText } = render(() => <HotkeySheet groups={groups} onEdit={onEdit} />);
    fireEvent.click(getByText("Open"));
    expect(onEdit).toHaveBeenCalledWith("open");
    fireEvent.click(getByText("Edit Keymap…"));
    expect(onEdit).toHaveBeenLastCalledWith(null);
  });

  test("fromSchema makes one group per section of keybind settings", () => {
    const schema: SettingsTab[] = [
      {
        id: "t",
        label: "T",
        pages: [
          {
            id: "tools",
            label: "Tools",
            sections: [
              {
                title: "Brush",
                settings: [
                  { key: "b.size", label: "Size Up", type: "keybind", default: ["]"], description: "Grow" },
                  { key: "b.x", label: "Other", type: "toggle", default: true },
                ],
              },
              { title: "None", settings: [{ key: "n", label: "N", type: "text", default: "" }] },
            ],
          },
        ],
      },
    ];
    expect(HotkeySheet.fromSchema(schema, { "b.size": ["Ctrl", "]"] })).toEqual([
      {
        title: "Brush",
        scope: "Tools",
        items: [{ id: "b.size", label: "Size Up", keys: ["Ctrl", "]"], changed: true, hint: "Grow" }],
      },
    ]);
  });
});
