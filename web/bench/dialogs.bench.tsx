// The dialogs and sheets that show a big collection: FileDialog over a 10 000-entry folder,
// ProgressDialog's 10 000-line log, CommandPalette over 10 000 commands, HotkeySheet over 2 000
// bindings, and SettingsPanel at 2 000 and 10 000 settings.

import { createSignal } from "solid-js";
import { beforeAll, test } from "vitest";
import { FileDialog } from "../packages/forge-solid/src/dialogs/FileDialog.tsx";
import { ProgressDialog } from "../packages/forge-solid/src/dialogs/ProgressDialog.tsx";
import { CommandPalette } from "../packages/forge-solid/src/palette/CommandPalette.tsx";
import { HotkeySheet } from "../packages/forge-solid/src/palette/HotkeySheet.tsx";
import { bigSchema, fileEntries, hotkeyGroups, paletteCommands, SCALE as N } from "../packages/forge-solid/src/scale.test-util.ts";
import { SettingsPanel } from "../packages/forge-solid/src/settings/SettingsPanel.tsx";
import { loadForge, type Mounted, measure, mount, settle, typeInto } from "./harness.tsx";

beforeAll(loadForge);

test("FileDialog", async ({ bench }) => {
  const big = fileEntries(N);
  const ui = () => (
    <div style={{ position: "relative", width: "900px", height: "560px" }}>
      <FileDialog inline fs={() => big} autoFocus={false} />
    </div>
  );
  let m: Mounted | undefined;
  await measure(bench, "filedialog.10k.mount.frame", () => {
    m = mount(ui);
  }, { afterEach: () => m?.dispose(), iterations: 15 });

  m = mount(ui);
  await settle();
  const filter = m.el.querySelector('input[placeholder^="Filter"]') as HTMLInputElement;
  let flip = false;
  // "tile_09" keeps 1 000 of the entries.
  await measure(bench, "filedialog.10k.filter.frame", () => {
    flip = !flip;
    typeInto(filter, flip ? "tile_09" : "");
  });
  typeInto(filter, "");
  await settle();
  const size = [...m.el.querySelectorAll<HTMLElement>("span")].find((s) => s.firstChild?.textContent === "Size") as HTMLElement;
  // Each click sorts by size, then reverses it.
  await measure(bench, "filedialog.10k.sort.frame", () => size.click());
  m.dispose();
});

test("ProgressDialog", async ({ bench }) => {
  const base = Array.from({ length: N }, (_, i) => `line ${i}`);
  let m: Mounted | undefined;
  await measure(bench, "progressdialog.10k.open.frame", () => {
    m = mount(() => (
      <div style={{ position: "relative", width: "600px", height: "500px" }}>
        <ProgressDialog title="Build" log={base} defaultLogOpen inline autoFocus={false} />
      </div>
    ));
  }, { afterEach: () => m?.dispose() });

  const [log, setLog] = createSignal(base);
  m = mount(() => (
    <div style={{ position: "relative", width: "600px", height: "500px" }}>
      <ProgressDialog title="Build" log={log()} defaultLogOpen inline autoFocus={false} />
    </div>
  ));
  await settle();
  let next = base;
  const reset = () => {
    next = base;
    setLog(base);
  };
  await measure(
    bench,
    "progressdialog.10k.append100.frame",
    () => {
      for (let i = 0; i < 100; i++) {
        next = next.concat([`more ${i}`]);
        setLog(next);
      }
    },
    { beforeEach: reset },
  );
  m.dispose();
});

test("CommandPalette", async ({ bench }) => {
  const many = paletteCommands(N);
  let m: Mounted | undefined;
  await measure(bench, "commandpalette.10k.mount.frame", () => {
    m = mount(() => (
      <div style={{ position: "relative", width: "700px", height: "500px" }}>
        <CommandPalette commands={many} inline />
      </div>
    ));
  }, { afterEach: () => m?.dispose() });

  m = mount(() => (
    <div style={{ position: "relative", width: "700px", height: "500px" }}>
      <CommandPalette commands={many} inline />
    </div>
  ));
  await settle();
  const input = m.el.querySelector("input") as HTMLInputElement;
  let flip = false;
  // A fuzzy query scores every command.
  await measure(bench, "commandpalette.10k.filter.frame", () => {
    flip = !flip;
    typeInto(input, flip ? "cmd 99" : "");
  });
  m.dispose();
});

// HotkeySheet mounts every row, in CSS columns; its stated budget is 2 000 rows. 300 is the size
// of a real app's keymap.
for (const total of [300, 2000]) {
  test(`HotkeySheet at ${total}`, async ({ bench }) => {
    const k = total >= 1000 ? `${total / 1000}k` : `${total}`;
    const groups = hotkeyGroups(total);
    let m: Mounted | undefined;
    await measure(bench, `hotkeysheet.${k}.mount.frame`, () => {
      m = mount(() => (
        <div style={{ position: "relative", width: "900px", height: "600px" }}>
          <HotkeySheet groups={groups} inline />
        </div>
      ));
    }, { afterEach: () => m?.dispose(), iterations: 15 });

    m = mount(() => (
      <div style={{ position: "relative", width: "900px", height: "600px" }}>
        <HotkeySheet groups={groups} inline />
      </div>
    ));
    await settle();
    const input = m.el.querySelector("input") as HTMLInputElement;
    let flip = false;
    // "action 1" keeps the bindings numbered 1, 10–19, 100–199, … (1 111 of 2 000; 111 of 300).
    await measure(bench, `hotkeysheet.${k}.filter.frame`, () => {
      flip = !flip;
      typeInto(input, flip ? "action 1" : "");
    });
    m.dispose();
  });
}

for (const total of [2000, 10000]) {
  test(`SettingsPanel at ${total}`, async ({ bench }) => {
    const k = `${total / 1000}k`;
    const schema = bigSchema(total);
    let m: Mounted | undefined;
    await measure(bench, `settingspanel.${k}.mount.frame`, () => {
      m = mount(() => <SettingsPanel schema={schema} height={460} />);
    }, { afterEach: () => m?.dispose() });

    const [values, setValues] = createSignal<Record<string, unknown>>({});
    m = mount(() => (
      <SettingsPanel schema={schema} values={values()} onChange={(key, v) => setValues((x) => ({ ...x, [key]: v }))} height={460} />
    ));
    await settle();
    const input = m.el.querySelector('input[placeholder="Search settings"]') as HTMLInputElement;
    const from = (q: string) => async () => {
      typeInto(input, q);
      await settle();
    };
    // "setting" matches every setting; "setting 1" about a ninth of them.
    await measure(bench, `settingspanel.${k}.searchall.frame`, () => typeInto(input, "setting"), { beforeEach: from("") });
    await measure(bench, `settingspanel.${k}.narrow.frame`, () => typeInto(input, "setting 1"), { beforeEach: from("setting") });
    await measure(bench, `settingspanel.${k}.clear.frame`, () => typeInto(input, ""), { beforeEach: from("setting 1") });
    m.dispose();
  });
}
