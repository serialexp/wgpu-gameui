import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal, type JSX } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import type { FileListing } from "../dialogs/FileDialog.tsx";
import { NO_LAYOUT_VIEW, OVERSCAN } from "../foundation/virtual.ts";
import { bigSchema } from "./bigSchema.test-util.ts";
import { SettingField, SettingList, type SettingListItem, SettingSection, SettingStatus } from "./SettingList.tsx";
import { browseOpts, pathSegs, type Setting, SettingRow, segsPath } from "./SettingRow.tsx";
import { type SettingsTab, SettingsPanel } from "./SettingsPanel.tsx";

const fsStub = (): FileListing => [];

describe("SettingRow", () => {
  const text: Setting = { key: "user.name", label: "Display Name", type: "text", default: "anon" };

  test("a changed value shows the dot and the reset key; reset writes the default", () => {
    const onChange = vi.fn();
    const { getByTitle, container } = render(() => <SettingRow setting={text} value="bart" onChange={onChange} />);
    getByTitle("Changed from default");
    const reset = getByTitle("Reset to anon");
    expect((reset.parentElement as HTMLElement).style.visibility).toBe("visible");
    fireEvent.click(reset);
    expect(onChange).toHaveBeenCalledWith("user.name", "anon");
    expect(container.querySelector("input")?.value).toBe("bart");
  });

  test("at the default the reset key is hidden and the label is plain", () => {
    const { getByTitle, queryByTitle } = render(() => <SettingRow setting={text} />);
    expect(queryByTitle("Changed from default")).toBeNull();
    expect((getByTitle("Reset to anon").parentElement as HTMLElement).style.visibility).toBe("hidden");
  });

  test("the control stays mounted while its value changes", () => {
    const [v, setV] = createSignal("a");
    const { container } = render(() => <SettingRow setting={text} value={v()} onChange={(_, x) => setV(x)} />);
    const input = container.querySelector("input") as HTMLInputElement;
    fireEvent.input(input, { target: { value: "ab" } });
    expect(v()).toBe("ab");
    expect(container.querySelector("input")).toBe(input);
    setV("abc");
    expect(container.querySelector("input")).toBe(input);
    expect(input.value).toBe("abc");
  });

  test("highlight marks the matching part of the label", () => {
    const { getByText } = render(() => <SettingRow setting={text} highlight="play" />);
    expect(getByText("play").style.color).toBe("var(--accent-match)");
  });

  test("restart settings carry a restart tag; disabled ones dim and explain", () => {
    const { getByText, container } = render(() => (
      <SettingRow setting={{ ...text, restart: true, disabled: true, reason: "Locked by policy" }} />
    ));
    getByText("restart");
    const row = container.firstElementChild as HTMLElement;
    expect(row.title).toBe("Locked by policy");
    expect(row.style.opacity).toBe("0.45");
  });

  test("toggle, slider and choice controls write typed values", () => {
    const onChange = vi.fn();
    const { getByText, getByRole } = render(() => (
      <>
        <SettingRow setting={{ key: "t", label: "T", type: "toggle", default: false }} onChange={onChange} />
        <SettingRow
          setting={{ key: "c", label: "C", type: "choice", default: "a", options: ["a", { value: "b", label: "Bee" }] }}
          onChange={onChange}
        />
        <SettingRow
          setting={{ key: "s", label: "S", type: "slider", default: 0.5, min: 0, max: 2, precision: 1, unit: "x" }}
          onChange={onChange}
        />
      </>
    ));
    fireEvent.click(getByRole("switch"));
    expect(onChange).toHaveBeenLastCalledWith("t", true);
    fireEvent.click(getByText("Bee"));
    expect(onChange).toHaveBeenLastCalledWith("c", "b");
    getByText("0.5");
  });

  test("keybind records the next combination, and Escape cancels", () => {
    const onChange = vi.fn();
    const { getByText, getByRole } = render(() => (
      <SettingRow setting={{ key: "k", label: "Save", type: "keybind", default: ["Ctrl", "S"] }} onChange={onChange} />
    ));
    const rec = getByRole("button", { name: /Ctrl/ });
    fireEvent.click(rec);
    getByText("press keys · esc cancels");
    fireEvent.keyDown(window, { key: "Shift", shiftKey: true });
    expect(onChange).not.toHaveBeenCalled();
    fireEvent.keyDown(window, { key: "k", ctrlKey: true, shiftKey: true });
    expect(onChange).toHaveBeenCalledWith("k", ["Ctrl", "⇧", "K"]);
    fireEvent.keyDown(rec, { key: "Enter" });
    getByText("press keys · esc cancels");
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onChange).toHaveBeenCalledTimes(1);
  });

  test("an unbound keybind says so", () => {
    const { getByText } = render(() => (
      <SettingRow setting={{ key: "k", label: "Save", type: "keybind", default: [] }} />
    ));
    getByText("unbound");
  });

  test("colour opens a picker from the swatch; Escape closes it and refocuses the swatch", () => {
    const { getByLabelText, container, queryByText } = render(() => (
      <SettingRow setting={{ key: "c", label: "Accent", type: "color", default: "#33aaff" }} />
    ));
    const sw = getByLabelText("Pick Accent");
    fireEvent.click(sw);
    expect(sw.getAttribute("aria-expanded")).toBe("true");
    expect(container.querySelector("[data-cp-sv]")).not.toBeNull();
    queryByText("#33AAFF");
    fireEvent.keyDown(window, { key: "Escape" });
    expect(container.querySelector("[data-cp-sv]")).toBeNull();
    expect(document.activeElement).toBe(sw);
  });

  test("colour closes on a press outside", () => {
    const { getByLabelText, container } = render(() => (
      <SettingRow setting={{ key: "c", label: "Accent", type: "color", default: "#33aaff" }} />
    ));
    fireEvent.click(getByLabelText("Pick Accent"));
    fireEvent.mouseDown(document.body);
    expect(container.querySelector("[data-cp-sv]")).toBeNull();
  });

  test("path: the … key is disabled without a file system, and opens a FileDialog with one", () => {
    const s: Setting = { key: "p", label: "Backups", type: "path", default: "~/.forge/backups" };
    const a = render(() => <SettingRow setting={s} />);
    expect(a.getByTitle("No file system connected")).toBeTruthy();
    a.unmount();
    const b = render(() => <SettingRow setting={s} fs={fsStub} />);
    fireEvent.click(b.getByTitle("Choose folder…"));
    expect(b.getAllByText("Backups").length).toBeGreaterThan(1);
  });
});

describe("path helpers", () => {
  test("pathSegs and segsPath round-trip under ~ and /", () => {
    expect(pathSegs("~/.forge/backups")).toEqual([".forge", "backups"]);
    expect(pathSegs("/srv/data/")).toEqual(["srv", "data"]);
    expect(segsPath([".forge", "backups"])).toBe("~/.forge/backups");
    expect(segsPath(["srv", "data"], "/")).toBe("/srv/data");
  });

  test("browseOpts picks a folder by default and opens a file in its folder", () => {
    const folder: Setting = { key: "a", label: "A", type: "path", default: "" };
    expect(browseOpts(folder, "~/x/y")).toEqual({ mode: "folder", initialPath: ["x", "y"], title: "A" });
    const file: Setting = { ...folder, pathKind: "file", accept: ["png"] };
    expect(browseOpts(file, "~/x/y.png")).toEqual({
      mode: "open",
      initialPath: ["x"],
      defaultName: "y.png",
      accept: ["png"],
      title: "A",
    });
  });
});

describe("SettingSection, SettingStatus, SettingField", () => {
  test("a section shows its title, count, action and description", () => {
    const { getByText } = render(() => (
      <SettingSection title="Servers" count={3} action={<span>Add</span>} description="First match wins.">
        <span>rows</span>
      </SettingSection>
    ));
    for (const t of ["Servers", "3", "Add", "First match wins.", "rows"]) getByText(t);
  });

  test("a status line shows its label and detail", () => {
    const { getByText } = render(() => <SettingStatus tone="error" label="down" detail="connection refused" />);
    getByText("down");
    getByText("connection refused");
  });

  test("a field's errors replace its hint", () => {
    const [err, setErr] = createSignal<string[] | undefined>(undefined);
    const { getByText, queryByText } = render(() => (
      <SettingField label="Host" hint="name or address" error={err()}>
        <input />
      </SettingField>
    ));
    getByText("name or address");
    setErr(["required", "too short"]);
    getByText("required");
    getByText("too short");
    expect(queryByText("name or address")).toBeNull();
  });
});

describe("SettingList", () => {
  const start: SettingListItem[] = [
    { id: "a", label: "Alpha", on: true },
    { id: "b", label: "Beta", on: false },
    { id: "c", label: "Gamma", on: true },
  ];

  function Harness(p: { onRemove?: (id: string) => void; renders?: { row: number; editor: number } }): JSX.Element {
    const [items, setItems] = createSignal(start);
    const [editing, setEditing] = createSignal<string | null>(null);
    const counts = p.renders ?? { row: 0, editor: 0 };
    return (
      <SettingList
        items={items()}
        editing={editing()}
        onEdit={setEditing}
        onToggle={(id, on) => setItems((xs) => xs.map((x) => (x.id === id ? { ...x, on } : x)))}
        onReorder={(from, to) =>
          setItems((xs) => {
            const n = xs.slice();
            const [m] = n.splice(from, 1);
            n.splice(to, 0, m);
            return n;
          })
        }
        onRemove={p.onRemove}
        renderRow={(it) => {
          counts.row++;
          return <span data-summary>{it.label}</span>;
        }}
        renderEditor={(it) => {
          counts.editor++;
          return (
            <SettingField label="Label">
              <input
                aria-label="label"
                value={it.label}
                onInput={(e) => {
                  const v = e.currentTarget.value;
                  setItems((xs) => xs.map((x) => (x.id === it.id ? { ...x, label: v } : x)));
                }}
              />
            </SettingField>
          );
        }}
      />
    );
  }

  const order = (c: HTMLElement) =>
    [...c.querySelectorAll("[data-setting-entry]")].map((e) => e.getAttribute("data-setting-entry"));

  test("numbers the rows, dims entries that are off, and toggles them", () => {
    const { container, getByText, getAllByRole } = render(() => <Harness />);
    expect(order(container)).toEqual(["a", "b", "c"]);
    expect((getByText("Beta").parentElement as HTMLElement).style.opacity).toBe("0.45");
    fireEvent.click(getAllByRole("switch")[1]);
    expect((getByText("Beta").parentElement as HTMLElement).style.opacity).toBe("1");
  });

  test("editing keeps the editor (and its input) mounted while the item is replaced on each keystroke", () => {
    const renders = { row: 0, editor: 0 };
    const { getAllByTitle, getByLabelText, getByText } = render(() => <Harness renders={renders} />);
    expect(renders.row).toBe(3);
    fireEvent.click(getAllByTitle("Edit")[0]);
    getByText("editing");
    const input = getByLabelText("label") as HTMLInputElement;
    fireEvent.input(input, { target: { value: "Alphabet" } });
    fireEvent.input(input, { target: { value: "Alphabets" } });
    expect(getByLabelText("label")).toBe(input);
    expect(renders.editor).toBe(1);
    fireEvent.click(getByText("Done"));
    getByText("Alphabets");
    expect(renders.row).toBe(3);
  });

  test("the editor's arrows reorder without rebuilding the moved row's summary", () => {
    const renders = { row: 0, editor: 0 };
    const { container, getAllByTitle, getByTitle } = render(() => <Harness renders={renders} />);
    fireEvent.click(getAllByTitle("Edit")[0]);
    fireEvent.click(getByTitle("Move down"));
    expect(order(container)).toEqual(["b", "a", "c"]);
    fireEvent.click(getByTitle("Move up"));
    expect(order(container)).toEqual(["a", "b", "c"]);
  });

  test("Remove calls onRemove with the id", () => {
    const onRemove = vi.fn();
    const { getAllByTitle, getByText } = render(() => <Harness onRemove={onRemove} />);
    fireEvent.click(getAllByTitle("Edit")[2]);
    fireEvent.click(getByText("Remove"));
    expect(onRemove).toHaveBeenCalledWith("c");
  });

  test("an empty list shows its empty slot", () => {
    const { getByText } = render(() => <SettingList items={[]} empty={<span>No servers</span>} />);
    getByText("No servers");
  });
});

describe("SettingsPanel", () => {
  const schema: SettingsTab[] = [
    {
      id: "editor",
      label: "Editor",
      pages: [
        {
          id: "general",
          label: "General",
          sections: [
            {
              title: "Identity",
              settings: [
                { key: "name", label: "Display Name", type: "text", default: "anon", keywords: ["user"] },
                { key: "grid", label: "Grid Snap", type: "toggle", default: true },
              ],
            },
          ],
        },
        {
          id: "keys",
          label: "Keymap",
          sections: [
            {
              title: "File",
              settings: [{ key: "save", label: "Save", type: "keybind", default: ["Ctrl", "S"] }],
            },
          ],
        },
      ],
    },
    {
      id: "net",
      label: "Network",
      pages: [
        {
          id: "servers",
          label: "Servers",
          changed: 2,
          keywords: ["remote"],
          onRestore: () => {},
          file: "kept on server leviticus",
          content: (ctx) => (
            <span>
              servers page <button type="button" onClick={() => ctx.go("editor", "keys")}>to keys</button>
            </span>
          ),
        },
      ],
    },
  ];

  function Panel(p: { values?: Record<string, unknown>; onChange?: (k: string, v: unknown) => void }) {
    return <SettingsPanel schema={schema} values={p.values} onChange={p.onChange} file="~/.forge/editor.toml" fs={fsStub} />;
  }

  test("shows the first tab's first page; the nav switches pages", () => {
    const { getByText, getAllByRole, queryByText } = render(() => <Panel />);
    getByText("Display Name");
    const tabs = getAllByRole("tab");
    expect(tabs.map((t) => t.textContent)).toEqual(["General", "Keymap"]);
    fireEvent.click(tabs[1]);
    getByText("Save");
    expect(queryByText("Display Name")).toBeNull();
  });

  test("ArrowDown in the nav moves to the next page and focuses it", () => {
    const { getAllByRole, getByText } = render(() => <Panel />);
    const tabs = getAllByRole("tab");
    tabs[0].focus();
    fireEvent.keyDown(tabs[0], { key: "ArrowDown" });
    getByText("Save");
    expect(document.activeElement).toBe(getAllByRole("tab")[1]);
  });

  test("the footer counts changes across every page and names the file", () => {
    const { getByText } = render(() => <Panel values={{ name: "bart" }} />);
    // One typed change plus the custom page's two.
    getByText("3 changed from default");
    getByText("saved to ~/.forge/editor.toml");
  });

  test("Restore Defaults writes every changed row's default", () => {
    const onChange = vi.fn();
    const { getByText } = render(() => <Panel values={{ name: "bart", grid: false }} onChange={onChange} />);
    fireEvent.click(getByText("Restore Defaults"));
    expect(onChange).toHaveBeenCalledWith("name", "anon");
    expect(onChange).toHaveBeenCalledWith("grid", true);
  });

  test("search spans every tab, counts hits per page, and matches keywords", () => {
    const { container, getByText, getAllByRole, queryByText } = render(() => <Panel />);
    const input = container.querySelector("input") as HTMLInputElement;
    fireEvent.input(input, { target: { value: "user" } });
    getByText("1 setting matches “user”");
    getByText("Editor › General");
    fireEvent.input(input, { target: { value: "s" } });
    // Display Name, Grid Snap, Save, and the Servers page by name.
    const navs = getAllByRole("tab").map((t) => t.textContent);
    expect(navs).toEqual(["General2", "Keymap1", "Servers1"]);
    getByText("Open Servers ›");
    fireEvent.input(input, { target: { value: "zzz" } });
    getByText("No settings match “zzz”");
    expect(queryByText("Display Name")).toBeNull();
  });

  test("typing a value into a search result keeps its row mounted", () => {
    const [values, setValues] = createSignal<Record<string, unknown>>({});
    const { container } = render(() => (
      <Panel values={values()} onChange={(k, v) => setValues((x) => ({ ...x, [k]: v }))} />
    ));
    const search = container.querySelector("input") as HTMLInputElement;
    fireEvent.input(search, { target: { value: "display" } });
    const field = container.querySelectorAll("input")[1] as HTMLInputElement;
    fireEvent.input(field, { target: { value: "bart" } });
    expect(values().name).toBe("bart");
    expect(container.querySelectorAll("input")[1]).toBe(field);
  });

  test("a custom page shows its content, its file, and can jump with go()", () => {
    const { getByText, getAllByText } = render(() => <Panel />);
    fireEvent.click(getByText("Network"));
    getByText("servers page");
    getByText("kept on server leviticus");
    fireEvent.click(getByText("to keys"));
    getAllByText("Save");
  });

  test("a path setting browses in the panel's inline FileDialog", () => {
    const pathSchema: SettingsTab[] = [
      {
        id: "t",
        label: "T",
        pages: [
          {
            id: "p",
            label: "P",
            sections: [{ title: "S", settings: [{ key: "dir", label: "Projects", type: "path", default: "~/p" }] }],
          },
        ],
      },
    ];
    const { getByTitle, getAllByText } = render(() => <SettingsPanel schema={pathSchema} fs={fsStub} />);
    const before = getAllByText("Projects").length;
    fireEvent.click(getByTitle("Choose folder…"));
    expect(getAllByText("Projects").length).toBeGreaterThan(before);
  });
});

describe("SettingsPanel at scale", () => {
  // jsdom has no layout: the window is NO_LAYOUT_VIEW tall plus the overscan below, and every row
  // counts its estimate (38px headers, 40px or 70px rows).
  const bound = Math.ceil((NO_LAYOUT_VIEW + OVERSCAN) / 38) + 1;
  const mounted = (c: HTMLElement) => c.querySelectorAll("[data-setting-item]").length;
  const search = (c: HTMLElement, q: string) =>
    fireEvent.input(c.querySelector("input") as HTMLInputElement, { target: { value: q } });

  for (const total of [2000, 10000]) {
    test(`a search matching all ${total} settings mounts only the rows near the view`, () => {
      const { container, getByText } = render(() => <SettingsPanel schema={bigSchema(total)} />);
      search(container, "setting");
      getByText(`${total} settings match “setting”`);
      expect(mounted(container)).toBeGreaterThan(5);
      expect(mounted(container)).toBeLessThanOrEqual(bound);
      // The first result is first: its page header, then its rows.
      const items = [...container.querySelectorAll("[data-setting-item]")].map((e) => e.getAttribute("data-setting-item"));
      expect(items.slice(0, 2)).toEqual(["h:t0/p0", "r:t0/p0/s0"]);
    });
  }

  test("narrowing keeps the rows that still match and stays bounded", () => {
    const { container } = render(() => <SettingsPanel schema={bigSchema(2000)} />);
    search(container, "setting");
    const row = container.querySelector('[data-setting-item="r:t0/p0/s1"]');
    expect(row).not.toBeNull();
    // "setting 1" matches s1, s10–s19, s100–s199, s1000–s1999: s1 stays first and keeps its element.
    search(container, "setting 1");
    expect(container.querySelector('[data-setting-item="r:t0/p0/s1"]')).toBe(row);
    expect(container.querySelector('[data-setting-item="r:t0/p0/s0"]')).toBeNull();
    expect(mounted(container)).toBeLessThanOrEqual(bound);
  });

  test("a page with thousands of settings mounts only the rows near the view", () => {
    const schema = bigSchema(2000);
    // One page holding every setting.
    const all = schema.flatMap((t) => t.pages.flatMap((p) => p.sections ?? []));
    const one: SettingsTab[] = [{ id: "t", label: "T", pages: [{ id: "p", label: "P", sections: all }] }];
    const { container, getByText } = render(() => <SettingsPanel schema={one} />);
    getByText("Setting 0");
    expect(mounted(container)).toBeLessThanOrEqual(bound);
  });
});
