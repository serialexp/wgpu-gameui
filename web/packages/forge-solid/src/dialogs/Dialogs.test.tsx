// The Dialogs group in jsdom: behaviour, focus and the countable side of the scale work (rows a
// 10 000-entry folder mounts, how often the listing is read, what a growing log rewrites).
// Layout-dependent behaviour (the window following a real scroller, the grid's measured columns)
// is in FileDialog.browser.test.tsx.

import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { NO_LAYOUT_VIEW, OVERSCAN } from "../foundation/virtual.ts";
import { AlertDialog } from "./AlertDialog.tsx";
import { ConfirmDialog } from "./ConfirmDialog.tsx";
import { type FileDialogProps, FileDialog, fileGridColumns, type FileListing, GRID_ALL } from "./FileDialog.tsx";
import { baseOf, extOf, type FileEntry, fmtDate, fmtSize, isHidden, samePath } from "./fileKit.tsx";
import { LOG_BLOCK, ProgressDialog, type ProgressStep } from "./ProgressDialog.tsx";
import { PromptDialog } from "./PromptDialog.tsx";

const key = (el: Element, k: string, init: KeyboardEventInit = {}) =>
  el.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true, cancelable: true, ...init }));
const button = (r: ReturnType<typeof render>, name: string) => r.getByText(name, { exact: true });
/** The input whose current value is `v` (Solid sets `value` as a property, not an attribute). */
const inputWith = (root: Element, v: string) =>
  ([...root.querySelectorAll("input")].find((i) => i.value === v) ?? null) as HTMLInputElement | null;

describe("fileKit", () => {
  test("names, sizes and dates", () => {
    expect(extOf("a.TAR.GZ")).toBe("gz");
    expect(extOf("README")).toBe("");
    expect(extOf(".gitignore")).toBe("");
    expect(baseOf("level.lvl")).toBe("level");
    expect(baseOf(".env")).toBe(".env");
    expect(isHidden({ name: ".x", kind: "file" })).toBe(true);
    expect(isHidden({ name: "x", kind: "file", hidden: true })).toBe(true);
    expect(isHidden({ name: "x", kind: "file" })).toBe(false);
    expect(samePath(["a", "b"], ["a", "b"])).toBe(true);
    expect(samePath(["a"], ["a", "b"])).toBe(false);
    expect(samePath(null, [])).toBe(false);
    expect(fmtSize(undefined)).toBe("—");
    expect(fmtSize(900)).toBe("900 B");
    expect(fmtSize(18.4e6)).toBe("17.5 MB");
    const now = new Date(2026, 9, 7, 14, 20).getTime();
    expect(fmtDate(now - 25 * 60e3, now)).toBe("Today 13:55");
    expect(fmtDate(now - 26 * 36e5, now)).toBe("Yesterday 12:20");
    expect(fmtDate(undefined, now)).toBe("—");
  });
});

describe("AlertDialog", () => {
  test("renders nothing when closed, the detail as mono, and OK focused", () => {
    const [open, setOpen] = createSignal(false);
    const onClose = vi.fn();
    const r = render(() => (
      <AlertDialog open={open()} title="Couldn't open" detail={"EBUSY\nlocked"} tone="error" onClose={onClose}>
        Body
      </AlertDialog>
    ));
    expect(r.queryByText("Couldn't open")).toBeNull();
    setOpen(true);
    expect(r.getByRole("alertdialog")).toBeTruthy();
    expect(r.container.querySelector("pre")?.textContent).toBe("EBUSY\nlocked");
    expect(document.activeElement?.textContent).toBe("OK");
    fireEvent.click(button(r, "OK"));
    expect(onClose).toHaveBeenCalledTimes(1);
    key(r.getByRole("alertdialog"), "Escape");
    expect(onClose).toHaveBeenCalledTimes(2);
  });

  test("autoFocus false leaves focus where it was", () => {
    const before = document.activeElement;
    render(() => <AlertDialog title="t" autoFocus={false} onClose={() => {}} />);
    expect(document.activeElement).toBe(before);
  });
});

describe("ConfirmDialog", () => {
  test("destructive focuses Cancel and passes the don't-ask state", () => {
    const onConfirm = vi.fn();
    const onCancel = vi.fn();
    const r = render(() => (
      <ConfirmDialog
        destructive
        title="Delete?"
        confirmLabel="Delete"
        dontAskLabel="Don't ask again"
        onConfirm={onConfirm}
        onCancel={onCancel}
      />
    ));
    expect(document.activeElement?.textContent).toBe("Cancel");
    fireEvent.click(r.getByText("Don't ask again"));
    fireEvent.click(button(r, "Delete"));
    expect(onConfirm).toHaveBeenCalledWith(true);
    key(r.getByRole("alertdialog"), "Escape");
    expect(onCancel).toHaveBeenCalledWith(true);
  });

  test("not destructive: the confirm key has focus, the alt key calls onAlt", () => {
    const onAlt = vi.fn();
    const r = render(() => <ConfirmDialog title="Save?" confirmLabel="Save" altLabel="Don't Save" onAlt={onAlt} />);
    expect(document.activeElement?.textContent).toBe("Save");
    fireEvent.click(button(r, "Don't Save"));
    expect(onAlt).toHaveBeenCalledWith(false);
  });
});

describe("PromptDialog", () => {
  test("selects the value, validates once touched, trims on submit", () => {
    const onSubmit = vi.fn();
    const r = render(() => (
      <PromptDialog
        title="Rename"
        label="Name"
        defaultValue="Props"
        hint="Shown in the outliner."
        validate={(v) => (v.trim() === "Terrain" ? "Taken" : null)}
        onSubmit={onSubmit}
      />
    ));
    const input = r.container.querySelector("input") as HTMLInputElement;
    expect(document.activeElement).toBe(input);
    expect([input.selectionStart, input.selectionEnd]).toEqual([0, 5]);
    expect(r.getByText("Shown in the outliner.")).toBeTruthy();
    fireEvent.input(input, { target: { value: "Terrain" } });
    expect(r.getByText("Taken")).toBeTruthy();
    expect(r.queryByText("Shown in the outliner.")).toBeNull();
    expect(input.getAttribute("aria-invalid")).toBe("true");
    key(input, "Enter");
    expect(onSubmit).not.toHaveBeenCalled();
    fireEvent.input(input, { target: { value: "  Props 2 " } });
    key(input, "Enter");
    expect(onSubmit).toHaveBeenCalledWith("Props 2");
  });

  test("required blocks an empty value; Esc cancels", () => {
    const onSubmit = vi.fn();
    const onCancel = vi.fn();
    const r = render(() => <PromptDialog title="Name" onSubmit={onSubmit} onCancel={onCancel} />);
    const input = r.container.querySelector("input") as HTMLInputElement;
    key(input, "Enter");
    expect(onSubmit).not.toHaveBeenCalled();
    key(input, "Escape");
    expect(onCancel).toHaveBeenCalledTimes(1);
  });
});

describe("ProgressDialog", () => {
  const steps = (states: ProgressStep["state"][]): ProgressStep[] =>
    states.map((state, i) => ({ id: `s${i}`, label: `Step ${i}`, state, total: i === 1 ? 10 : 0, count: 4 }));

  test("the status line for each state", () => {
    const [state, setState] = createSignal<"running" | "cancelling" | "done" | "error" | "cancelled">("running");
    const [s, setS] = createSignal(steps(["done", "running", "pending"]));
    const r = render(() => <ProgressDialog title="Build" state={state()} steps={s()} autoFocus={false} />);
    expect(r.getByText("Step 1 · 4 / 10", { selector: "[aria-live]" })).toBeTruthy();
    setState("cancelling");
    expect(r.getByText("Cancelling — finishing the current step…")).toBeTruthy();
    expect(button(r, "Cancelling…")).toBeTruthy();
    setS(steps(["done", "skipped", "skipped"]));
    setState("cancelled");
    expect(r.getByText("Cancelled after 1 of 3 steps")).toBeTruthy();
    setS(steps(["done", "error", "skipped"]));
    setState("error");
    expect(r.getByText("Failed at Step 1")).toBeTruthy();
    expect(r.getByRole("alertdialog")).toBeTruthy();
    setS(steps(["done", "warn", "done"]));
    setState("done");
    expect(r.getByText("Finished with 1 warning")).toBeTruthy();
  });

  test("bars layout: Step i / n and the step's own count, no list", () => {
    // `steps={steps(...)}` builds a new array on every read of the prop; the step lookups must
    // still agree (they compare by identity).
    const r = render(() => (
      <ProgressDialog title="Sync" layout="bars" steps={steps(["done", "running", "pending"])} autoFocus={false} />
    ));
    expect(r.getByText("Step 2 / 3")).toBeTruthy();
    expect(r.queryByText("Step 0")).toBeNull();
  });

  test("Esc runs in the background while running and closes when finished", () => {
    const onBackground = vi.fn();
    const onClose = vi.fn();
    const [state, setState] = createSignal<"running" | "done">("running");
    const r = render(() => (
      <ProgressDialog title="Bake" state={state()} onBackground={onBackground} onClose={onClose} onCancel={() => {}} />
    ));
    const dlg = r.getByRole("dialog");
    expect(document.activeElement?.textContent).toBe("Run in Background");
    key(dlg, "Escape");
    expect(onBackground).toHaveBeenCalledTimes(1);
    expect(onClose).not.toHaveBeenCalled();
    setState("done");
    key(dlg, "Escape");
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  test("Esc builds no ownerless computations (each press used to leak a memo)", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    try {
      const [state, setState] = createSignal<"running" | "done">("running");
      const r = render(() => (
        <ProgressDialog title="Bake" state={state()} onBackground={() => {}} onClose={() => {}} onCancel={() => {}} />
      ));
      const dlg = r.getByRole("dialog");
      for (let i = 0; i < 5; i++) key(dlg, "Escape");
      setState("done");
      for (let i = 0; i < 5; i++) key(dlg, "Escape");
      const leaks = warn.mock.calls.filter((c) => String(c[0]).includes("outside a `createRoot`"));
      expect(leaks).toHaveLength(0);
    } finally {
      warn.mockRestore();
    }
  });

  test("Esc while running without onBackground is not swallowed", () => {
    const outer = vi.fn();
    const r = render(() => (
      <div on:keydown={(e) => outer(e.key)}>
        <ProgressDialog title="Bake" autoFocus={false} onClose={() => {}} />
      </div>
    ));
    key(r.getByRole("dialog"), "Escape");
    expect(outer).toHaveBeenCalledWith("Escape");
  });

  test("error with onRetry: Close and Retry; Open Log calls onShowLog", () => {
    const onRetry = vi.fn();
    const onShowLog = vi.fn();
    const r = render(() => (
      <ProgressDialog
        title="Import"
        state="error"
        steps={steps(["done", "error"])}
        onRetry={onRetry}
        onShowLog={onShowLog}
        onClose={() => {}}
      />
    ));
    expect(document.activeElement?.textContent).toBe("Retry");
    fireEvent.click(button(r, "Retry"));
    fireEvent.click(button(r, "Open Log"));
    expect(onRetry).toHaveBeenCalledTimes(1);
    expect(onShowLog).toHaveBeenCalledTimes(1);
    expect(button(r, "Close")).toBeTruthy();
  });

  test("a 10 000-line log that grows by 100 appends them and removes nothing", async () => {
    const base = Array.from({ length: 10_000 }, (_, i) => `line ${i}`);
    const [log, setLog] = createSignal(base);
    const r = render(() => <ProgressDialog title="Build" log={log()} defaultLogOpen autoFocus={false} />);
    const pre = r.container.querySelector("pre") as HTMLPreElement;
    // Blocks break the lines between them; within a block they are joined with "\n".
    const text = () => [...pre.children].map((b) => b.textContent).join("\n");
    // Written whole, the log is cut into blocks of LOG_BLOCK lines.
    expect(pre.children.length).toBe(10_000 / LOG_BLOCK);
    expect(text().split("\n").length).toBe(10_000);
    await new Promise((res) => requestAnimationFrame(res));
    const writes = vi.spyOn(pre, "scrollTop", "set");
    let added = 0;
    let removed = 0;
    const mo = new MutationObserver((records) => {
      for (const m of records) {
        added += m.addedNodes.length;
        removed += m.removedNodes.length;
      }
    });
    mo.observe(pre, { childList: true });
    let next = base;
    for (let i = 0; i < 100; i++) {
      next = next.concat([`more ${i}`]);
      setLog(next);
    }
    mo.takeRecords().forEach((m) => {
      added += m.addedNodes.length;
      removed += m.removedNodes.length;
    });
    mo.disconnect();
    expect(removed).toBe(0);
    expect(added).toBe(100);
    // Following the tail scrolls once for the burst, on the next frame.
    expect(writes).not.toHaveBeenCalled();
    await new Promise((res) => requestAnimationFrame(res));
    expect(writes).toHaveBeenCalledTimes(1);
    writes.mockRestore();
    expect(text().split("\n").length).toBe(10_100);
    expect(text().endsWith("more 99")).toBe(true);
    // A replaced log (a new run) rewrites, as one block.
    setLog(["fresh"]);
    expect(pre.children.length).toBe(1);
    expect(text()).toBe("fresh");
    expect(r.getByText("1 lines")).toBeTruthy();
  });
});

// ── FileDialog ──

const T = new Date(2026, 9, 7, 14, 20).getTime();
const f = (name: string, size = 1000, x: Partial<FileEntry> = {}): FileEntry => ({ name, kind: "file", size, modified: T, ...x });
const d = (name: string, x: Partial<FileEntry> = {}): FileEntry => ({ name, kind: "folder", modified: T, ...x });

/** A small tree behind a signal, as an app's store would be; counts reads. */
function makeFs() {
  const tree: Record<string, FileListing> = {
    "": [d("levels", { count: 3 }), d("empty"), d("locked"), f("README.md"), f(".gitignore")],
    levels: [d("archive"), f("b.lvl", 300), f("a.lvl", 100), f("c.prefab", 200), f("notes.txt"), f(".hidden.lvl")],
    "levels/archive": [f("old.lvl")],
    empty: [],
    locked: { error: "EACCES" },
  };
  const [v, setV] = createSignal(0);
  const reads: string[] = [];
  const fs = (p: string[]): FileListing => {
    v();
    const k = p.join("/");
    reads.push(k);
    return k in tree ? tree[k] : { error: `No such folder: ${k}` };
  };
  const mkdir = (p: string[], n: string) => {
    const k = p.join("/");
    tree[k] = [...(tree[k] as FileEntry[]), d(n)];
    tree[k ? `${k}/${n}` : n] = [];
    setV((x) => x + 1);
  };
  return { fs, mkdir, reads };
}

/** A list row's name is the last span of its first cell; a grid tile's is its title. */
const cellName = (c: Element) =>
  c.hasAttribute("data-vrow")
    ? (c.getAttribute("title") ?? "")
    : (c.firstElementChild?.lastElementChild?.textContent ?? "");

function mountFd(props: Partial<FileDialogProps> = {}) {
  const t = makeFs();
  const r = render(() => (
    <FileDialog fs={t.fs} onCreateFolder={t.mkdir} rootLabel="forge" now={T} {...props} />
  ));
  const list = () => r.container.querySelector("[tabindex='0'] [data-fd-rows]")?.closest("[tabindex='0']") as HTMLElement;
  const names = () => [...r.container.querySelectorAll("[data-fd-cell]")].map(cellName);
  const row = (name: string) => [...r.container.querySelectorAll("[data-fd-cell]")].find((c) => cellName(c) === name) as HTMLElement;
  const crumbs = () => {
    const well = r.container.querySelector("[title='Click empty space or press ⌘L to type a path']");
    return [...(well?.children ?? [])].map((c) => c.textContent).filter((x) => x !== "›");
  };
  return { ...t, r, list, names, row, crumbs };
}

describe("FileDialog", () => {
  test("lists folders first, sorted by name; hidden entries need the toggle", () => {
    const t = mountFd({ initialPath: ["levels"] });
    expect(t.names()).toEqual(["archive", "a.lvl", "b.lvl", "c.prefab", "notes.txt"]);
    fireEvent.click(t.r.getByText("Hidden · 1"));
    expect(t.names()).toContain(".hidden.lvl");
  });

  test("sorting by a column, then reversing it", () => {
    const t = mountFd({ initialPath: ["levels"] });
    fireEvent.click(t.r.getByText("Size"));
    expect(t.names()).toEqual(["archive", "a.lvl", "c.prefab", "b.lvl", "notes.txt"]);
    fireEvent.click(t.r.getByText(/^Size/));
    expect(t.names()).toEqual(["archive", "notes.txt", "b.lvl", "c.prefab", "a.lvl"]);
  });

  test("open: focus starts on the listing; arrows select, Enter opens folders and confirms files", () => {
    const onConfirm = vi.fn();
    const t = mountFd({ initialPath: ["levels"], onConfirm });
    expect(document.activeElement).toBe(t.list());
    key(t.list(), "ArrowDown");
    expect(t.r.getByText("Open folder")).toBeTruthy();
    key(t.list(), "Enter");
    expect(t.crumbs()).toEqual(["forge", "levels", "archive"]);
    key(t.list(), "ArrowDown");
    key(t.list(), "Enter");
    expect(onConfirm).toHaveBeenCalledWith(
      expect.objectContaining({ path: ["levels", "archive"], name: "old.lvl" }),
    );
  });

  test("history: Backspace goes up, ⌥← and ⌥→ walk back and forward", () => {
    const t = mountFd({ initialPath: ["levels"] });
    key(t.list(), "Backspace");
    expect(t.crumbs()).toEqual(["forge"]);
    key(t.list(), "ArrowLeft", { altKey: true });
    expect(t.crumbs()).toEqual(["forge", "levels"]);
    key(t.list(), "ArrowRight", { altKey: true });
    expect(t.crumbs()).toEqual(["forge"]);
  });

  test("double-click opens a folder; a press selects", () => {
    const t = mountFd();
    fireEvent.mouseDown(t.row("README.md"));
    expect(t.r.getAllByText("README.md").length).toBeGreaterThan(1);
    fireEvent.dblClick(t.row("levels"));
    expect(t.crumbs()).toEqual(["forge", "levels"]);
  });

  test("type-ahead jumps to the first match", () => {
    const t = mountFd({ initialPath: ["levels"] });
    key(t.list(), "n");
    expect(t.r.getAllByText("notes.txt").length).toBeGreaterThan(1);
  });

  test("accepted types become chips; toggling all off says so", () => {
    const t = mountFd({ initialPath: ["levels"], accept: ["lvl", "prefab"] });
    expect(t.names()).toEqual(["archive", "a.lvl", "b.lvl", "c.prefab"]);
    fireEvent.click(t.r.getByText(".lvl"));
    expect(t.names()).toEqual(["archive", "c.prefab"]);
    fireEvent.click(t.r.getByText(".prefab"));
    expect(t.names()).toEqual(["archive"]);
    // One accepted type present: a caption, not chips.
    const one = mountFd({ initialPath: ["levels", "archive"], accept: ["lvl"] });
    expect(one.r.getByText(/Showing/).textContent).toBe("Showing .lvl · 1");
  });

  test("filter narrows by substring and says what it filtered", () => {
    const t = mountFd({ initialPath: ["levels"] });
    const search = t.r.getByPlaceholderText("Filter levels");
    fireEvent.input(search, { target: { value: "zzz" } });
    expect(t.names()).toEqual([]);
    expect(t.r.getByText("No matches")).toBeTruthy();
    fireEvent.input(search, { target: { value: ".LVL" } });
    expect(t.names()).toEqual(["a.lvl", "b.lvl"]);
  });

  test("empty, error and missing folders", () => {
    const t = mountFd({ initialPath: ["empty"] });
    expect(t.r.getByText("Empty folder")).toBeTruthy();
    const e = mountFd({ initialPath: ["locked"] });
    expect(e.r.getByText("Can't open locked")).toBeTruthy();
    expect(e.r.getByText("EACCES")).toBeTruthy();
  });

  test("typing a path: an unknown one shows the error, a good one navigates", () => {
    const t = mountFd();
    key(t.list(), "/");
    const input = inputWith(t.r.container, "forge") as HTMLInputElement;
    expect(input).toBeTruthy();
    fireEvent.input(input, { target: { value: "forge/nope" } });
    key(input, "Enter");
    expect(t.r.getByText("No such folder: nope")).toBeTruthy();
    fireEvent.input(input, { target: { value: "forge/levels/archive" } });
    key(input, "Enter");
    expect(t.crumbs()).toEqual(["forge", "levels", "archive"]);
  });

  test("new folder: its keys stay in the input, Enter creates and selects it", async () => {
    const onCreate = vi.fn();
    const t = makeFs();
    const r = render(() => (
      <FileDialog
        fs={t.fs}
        rootLabel="forge"
        initialPath={["levels"]}
        onCreateFolder={(p, n) => {
          onCreate(p, n);
          t.mkdir(p, n);
        }}
      />
    ));
    fireEvent.click(r.getByTitle("New folder (⇧⌘N)").firstElementChild as HTMLElement);
    await Promise.resolve();
    const input = inputWith(r.container, "New folder") as HTMLInputElement;
    expect(input).toBeTruthy();
    expect(document.activeElement).toBe(input);
    // Upstream let these reach the listing: Backspace went up a folder, letters jumped the selection.
    key(input, "Backspace");
    key(input, "a");
    expect(r.getAllByText("levels").length).toBeGreaterThan(0);
    expect(input.isConnected).toBe(true);
    fireEvent.input(input, { target: { value: "archive" } });
    expect(r.getByText("Already exists")).toBeTruthy();
    fireEvent.input(input, { target: { value: "maps" } });
    key(input, "Enter");
    expect(onCreate).toHaveBeenCalledWith(["levels"], "maps");
    expect(r.getAllByText("maps").length).toBeGreaterThan(1);
  });

  test("Esc backs out: path edit, then new folder, then cancel", () => {
    const onCancel = vi.fn();
    const t = mountFd({ initialPath: ["levels"], onCancel });
    const dlg = t.r.getByRole("dialog");
    key(t.list(), "/");
    const path = inputWith(t.r.container, "forge/levels") as HTMLInputElement;
    key(path, "Escape");
    expect(inputWith(t.r.container, "forge/levels")).toBeNull();
    fireEvent.click(t.r.getByTitle("New folder (⇧⌘N)").firstElementChild as HTMLElement);
    const nd = inputWith(t.r.container, "New folder") as HTMLInputElement;
    key(nd, "Escape");
    expect(inputWith(t.r.container, "New folder")).toBeNull();
    expect(onCancel).not.toHaveBeenCalled();
    key(dlg, "Escape");
    expect(onCancel).toHaveBeenCalledTimes(1);
  });

  test("save: the extension is appended, an existing name becomes Replace", () => {
    const onConfirm = vi.fn();
    const t = mountFd({ mode: "save", initialPath: ["levels"], saveExt: "lvl", defaultName: "new.lvl", onConfirm });
    const name = inputWith(t.r.container, "new.lvl") as HTMLInputElement;
    expect(document.activeElement).toBe(name);
    expect([name.selectionStart, name.selectionEnd]).toEqual([0, 3]);
    fireEvent.input(name, { target: { value: "a" } });
    expect(button(t.r, "Replace")).toBeTruthy();
    expect(t.r.getByText("Replaces the existing file")).toBeTruthy();
    key(name, "Enter");
    expect(onConfirm).toHaveBeenCalledWith({ path: ["levels"], name: "a.lvl", replaces: true });
    fireEvent.input(name, { target: { value: "x/y" } });
    expect(t.r.getByText("Names can't contain / \\ or :")).toBeTruthy();
    // Picking a file takes its name.
    fireEvent.mouseDown(t.row("c.prefab"));
    expect(name.value).toBe("c.prefab");
  });

  test("folder mode: files are dimmed and unpickable; Choose returns the selected folder", () => {
    const onConfirm = vi.fn();
    const t = mountFd({ mode: "folder", onConfirm });
    fireEvent.mouseDown(t.row("README.md"));
    expect(t.r.getByText("forge", { selector: "span span" })).toBeTruthy();
    fireEvent.mouseDown(t.row("levels"));
    fireEvent.click(t.r.getByText("Choose", { selector: "[role=button] span" }));
    expect(onConfirm).toHaveBeenCalledWith({ path: ["levels"] });
  });

  test("places, pins and recent files", () => {
    const onFav = vi.fn();
    const onConfirm = vi.fn();
    const t = mountFd({
      places: [{ label: "Levels", path: ["levels"] }],
      favourites: [{ path: ["levels", "archive"], label: "Archive" }],
      recent: [{ ...f("a.lvl"), dir: ["levels"] }],
      onFavouritesChange: onFav,
      onConfirm,
    });
    fireEvent.click(t.r.getByText("Archive"));
    expect(t.crumbs()).toEqual(["forge", "levels", "archive"]);
    fireEvent.click(t.r.getByTitle("Unpin from Places").firstElementChild as HTMLElement);
    expect(onFav).toHaveBeenLastCalledWith([]);
    expect(t.r.queryByText("Archive")).toBeNull();
    fireEvent.click(t.r.getByTitle("Pin to Places").firstElementChild as HTMLElement);
    expect(onFav).toHaveBeenLastCalledWith([{ path: ["levels", "archive"] }]);
    fireEvent.click(t.r.getByText("Levels"));
    expect(t.r.getByTitle("Already in Places")).toBeTruthy();
    fireEvent.click(t.r.getByText("Recent files"));
    expect(t.crumbs()).toEqual(["Recent"]);
    expect(t.r.getByText("Folder")).toBeTruthy();
    fireEvent.dblClick(t.row("a.lvl"));
    expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ path: ["levels"], name: "a.lvl" }));
  });

  test("the listing follows the fs's signal and is read once per folder, not per key", () => {
    const t = mountFd({ initialPath: ["levels"] });
    const reads = () => t.reads.filter((k) => k === "levels").length;
    expect(reads()).toBe(1);
    fireEvent.click(t.r.getByText("Size"));
    for (let i = 0; i < 4; i++) key(t.list(), "ArrowDown");
    fireEvent.mouseEnter(t.row("a.lvl"));
    expect(reads()).toBe(1);
    t.mkdir(["levels"], "new");
    expect(reads()).toBe(2);
    expect(t.names()).toContain("new");
  });
});

describe("FileDialog at 10 000 entries", () => {
  const big = Array.from({ length: 10_000 }, (_, i) => f(`tile_${String(i).padStart(5, "0")}.lvl`, i));
  const fs = (p: string[]): FileListing => (p.length ? [] : big);

  test("the list mounts the window, not the folder, and the arrows move it", () => {
    const r = render(() => <FileDialog fs={fs} autoFocus={false} />);
    const cells = () => r.container.querySelectorAll("[data-fd-cell]").length;
    // No layout in jsdom: the window assumes NO_LAYOUT_VIEW plus the overscan below it.
    const bound = Math.floor((NO_LAYOUT_VIEW + OVERSCAN) / 22) + 1;
    expect(cells()).toBeGreaterThan(0);
    expect(cells()).toBeLessThanOrEqual(bound);
    const list = r.container.querySelector("[data-fd-rows]")?.closest("[tabindex='0']") as HTMLElement;
    key(list, "t");
    expect(cells()).toBeLessThanOrEqual(bound);
  });

  test("the grid mounts every tile up to GRID_ALL, then rows of the window", () => {
    const small = big.slice(0, GRID_ALL);
    const a = render(() => <FileDialog fs={() => small} initialView="grid" autoFocus={false} />);
    expect(a.container.querySelectorAll("[data-fd-cell]").length).toBe(GRID_ALL);
    const b = render(() => <FileDialog fs={fs} initialView="grid" autoFocus={false} />);
    const n = b.container.querySelectorAll("[data-fd-cell]").length;
    // Four columns without layout, rows of the fallback tile height.
    expect(n).toBeGreaterThan(0);
    expect(n).toBeLessThanOrEqual((Math.floor((NO_LAYOUT_VIEW + OVERSCAN) / 98) + 1) * 4);
  });

  test("fileGridColumns matches auto-fill minmax(86px, 1fr) with a 4px gap", () => {
    expect(fileGridColumns(0)).toBe(1);
    expect(fileGridColumns(85)).toBe(1);
    expect(fileGridColumns(176)).toBe(2);
    expect(fileGridColumns(175)).toBe(1);
    expect(fileGridColumns(452)).toBe(5);
  });
});
