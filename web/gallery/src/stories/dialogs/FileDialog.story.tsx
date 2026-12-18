import { FileDialog, type FileDialogProps, SegmentedTabs } from "@aeolun/forge-solid";
import { createSignal, For, Show } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { demoFs, favourites, mkdir, NOW, places, recent } from "./demoFs.ts";
import { Stage, Stages } from "./Stage.tsx";

export const claims = ["dialogs/FileDialog"];

type Mode = "open" | "save" | "folder";
const CFG: Record<Mode, Partial<FileDialogProps>> = {
  open: { title: "Open level", initialPath: ["levels"], accept: ["lvl", "prefab"] },
  save: {
    title: "Save level as",
    initialPath: ["levels"],
    accept: ["lvl"],
    saveExt: "lvl",
    defaultName: "city_block_09.lvl",
    initialView: "grid",
  },
  folder: { title: "Export to", initialPath: ["exports"] },
};

const STATES: [string, Partial<FileDialogProps>][] = [
  ["Loading", { initialPath: ["slow"], accept: ["lvl"] }],
  ["Permission error", { initialPath: ["locked"], accept: ["lvl"] }],
  ["Only other types here", { initialPath: [], accept: ["lvl", "prefab"], title: "Open level" }],
  [
    ">3 types · top 3 + “+N” · grid",
    { initialPath: ["textures"], accept: ["png", "ktx2", "exr", "tga", "psd"], title: "Choose texture", initialView: "grid" },
  ],
  ["Empty folder", { initialPath: ["empty"], mode: "save", saveExt: "lvl", defaultName: "untitled.lvl" }],
  ["Folder mode · files dimmed", { initialPath: ["levels"], mode: "folder", title: "Move to" }],
  ["10 000 files · list (virtualised)", { initialPath: ["tiles"], title: "Open tile" }],
  ["10 000 files · grid (virtualised)", { initialPath: ["tiles"], title: "Open tile", initialView: "grid" }],
];

export default function FileDialogStory() {
  const [mode, setMode] = createSignal<Mode>("open");
  const [log, setLog] = createSignal<string | null>(null);
  // n counts reopenings: the first dialog mounts without focus (it would scroll the gallery to
  // it on load); every later one focuses, as upstream's card does.
  const [n, setN] = createSignal(0);
  const again = () => {
    setLog(null);
    setN(n() + 1);
  };
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "18px", width: "100%" }}>
      <Row caption="⌘L or / type a path · ⌫ up · type to jump · try “locked”, “slow”, “empty”, “tiles”" align="start">
        <div style={{ display: "flex", "flex-direction": "column", gap: "10px", width: "100%" }}>
          <div style={{ width: "300px" }}>
            <SegmentedTabs
              tabs={[
                { id: "open", label: "Open file" },
                { id: "save", label: "Save as" },
                { id: "folder", label: "Choose folder" },
              ]}
              value={mode()}
              onChange={(m) => {
                setMode(m as Mode);
                again();
              }}
            />
          </div>
          <Stage name="" height={570} closed={log() != null} msg={log() ?? ""} onReopen={again}>
            <Show when={`${mode()}${n()}`} keyed>
              {(_) => (
                <FileDialog
                  inline
                  mode={mode()}
                  {...CFG[mode()]}
                  autoFocus={n() > 0}
                  fs={demoFs}
                  rootLabel="forge"
                  places={places}
                  favourites={favourites}
                  recent={recent}
                  now={NOW}
                  width={840}
                  height={540}
                  onCreateFolder={mkdir}
                  onConfirm={(r) =>
                    setLog(`→ ${["forge", ...r.path, r.name].filter(Boolean).join("/")}${r.replaces ? " · replace" : ""}`)
                  }
                  onCancel={() => setLog("→ cancelled")}
                />
              )}
            </Show>
          </Stage>
        </div>
      </Row>
      <Row caption="states · all inline, none focused" align="start">
        <Stages cols={2}>
          <For each={STATES}>
            {([t, p]) => (
              <Stage name={t} height={360}>
                <FileDialog
                  fs={demoFs}
                  rootLabel="forge"
                  places={places}
                  favourites={favourites}
                  now={NOW}
                  width={640}
                  height={340}
                  inline
                  autoFocus={false}
                  onConfirm={() => {}}
                  onCancel={() => {}}
                  {...p}
                />
              </Stage>
            )}
          </For>
        </Stages>
      </Row>
    </div>
  );
}
