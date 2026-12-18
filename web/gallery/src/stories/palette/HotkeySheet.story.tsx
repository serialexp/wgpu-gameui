import { HotkeySheet, Key, Keycap, type SettingsTab } from "@aeolun/forge-solid";
import { createSignal, onCleanup } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["palette/HotkeySheet"];

const kb = (key: string, label: string, def: string[], description?: string) => ({
  key,
  label,
  type: "keybind" as const,
  default: def,
  description,
});
const SCHEMA: SettingsTab[] = [
  {
    id: "keymap",
    label: "Keymap",
    pages: [
      {
        id: "global",
        label: "Global",
        sections: [
          {
            title: "File",
            settings: [
              kb("k.new", "New Level", ["Ctrl", "N"]),
              kb("k.open", "Open…", ["Ctrl", "O"]),
              kb("k.save", "Save", ["Ctrl", "S"]),
              kb("k.saveas", "Save As…", ["Ctrl", "⇧", "S"]),
            ],
          },
          {
            title: "Edit",
            settings: [
              kb("k.undo", "Undo", ["Ctrl", "Z"]),
              kb("k.redo", "Redo", ["Ctrl", "⇧", "Z"]),
              kb("k.dup", "Duplicate", ["Ctrl", "D"]),
              kb("k.del", "Delete", ["Del"]),
              kb("k.all", "Select All", ["Ctrl", "A"]),
            ],
          },
          {
            title: "Window",
            settings: [
              kb("k.palette", "Command Palette", ["Ctrl", "K"]),
              kb("k.sheet", "Keyboard Shortcuts", ["?"]),
              kb("k.console", "Toggle Console", ["Ctrl", "`"]),
              kb("k.settings", "Settings…", ["Ctrl", ","]),
            ],
          },
        ],
      },
      {
        id: "viewport",
        label: "Viewport",
        sections: [
          {
            title: "View",
            settings: [
              kb("k.frame", "Frame Selection", ["F"], "Fit the selection in the viewport"),
              kb("k.persp", "Toggle Perspective", ["Num5"]),
              kb("k.grid", "Toggle Grid", ["G"]),
              kb("k.wire", "Wireframe", ["Alt", "W"]),
              kb("k.iso", "Isolate Selection", ["Alt", "H"]),
            ],
          },
          {
            title: "Snapping",
            settings: [
              kb("k.snap", "Toggle Snap", ["Ctrl", "G"]),
              kb("k.snapv", "Snap to Vertex", ["V"]),
              kb("k.gridup", "Grid Size Up", ["]"]),
              kb("k.griddn", "Grid Size Down", ["["]),
            ],
          },
        ],
      },
      {
        id: "tools",
        label: "Tools",
        sections: [
          {
            title: "Transform",
            settings: [
              kb("k.select", "Select", ["Q"]),
              kb("k.move", "Move", ["W"]),
              kb("k.rotate", "Rotate", ["E"]),
              kb("k.scale", "Scale", ["R"]),
              kb("k.space", "Toggle Local / World", ["X"]),
            ],
          },
          {
            title: "Paint",
            settings: [
              kb("k.brush", "Brush", ["B"]),
              kb("k.fill", "Fill", ["⇧", "B"]),
              kb("k.erase", "Erase", ["Alt", "B"]),
              kb("k.pick", "Eyedropper", ["I"]),
            ],
          },
          {
            title: "Timeline",
            settings: [
              kb("k.play", "Play / Pause", ["Space"]),
              kb("k.key", "Add Key", ["K"]),
              kb("k.next", "Next Frame", ["."]),
              kb("k.prev", "Previous Frame", [","]),
              kb("k.marker", "Add Marker", ["M"]),
            ],
          },
        ],
      },
    ],
  },
];
// Two user rebinds: Frame Selection moved to Ctrl+F, Grid Size Up moved onto G, which clashes with Toggle Grid.
const GROUPS = HotkeySheet.fromSchema(SCHEMA, { "k.frame": ["Ctrl", "F"], "k.gridup": ["G"] });

const STATUS = {
  position: "absolute",
  left: 0,
  right: 0,
  bottom: 0,
  height: "26px",
  display: "flex",
  "align-items": "center",
  gap: "14px",
  padding: "0 10px",
  background: "var(--surface-status)",
  "border-top": "1px solid var(--rule)",
  "font-family": "var(--font-mono)",
  "font-size": "var(--text-meta)",
  color: "var(--ink-muted)",
} as const;

export default function HotkeySheetStory() {
  const [open, setOpen] = createSignal(true);
  const [last, setLast] = createSignal("");
  const key = (e: KeyboardEvent) => {
    if (!open() && (e.key === "?" || ((e.ctrlKey || e.metaKey) && e.key === "/"))) {
      e.preventDefault();
      setOpen(true);
    }
  };
  window.addEventListener("keydown", key);
  onCleanup(() => window.removeEventListener("keydown", key));
  return (
    <Row caption="filter · hold a modifier to light its bindings · the G clash is flagged · ? reopens" align="start">
      <div style={{ position: "relative", width: "760px", height: "520px", overflow: "hidden", background: "var(--surface-viewport)" }}>
        <div style={STATUS}>
          <span>{last() ? `edit: ${last()}` : ""}</span>
          <span style={{ "margin-left": "auto", display: "flex", gap: "6px", "align-items": "center" }}>
            <Key tone="ghost" pad="0 6px" fontSize={10} faceStyle={{ height: "16px" }} onClick={() => setOpen(true)}>
              Open
            </Key>
            <Keycap variant="flat" keys={["?"]} />
            shortcuts
          </span>
        </div>
        <HotkeySheet
          inline
          open={open()}
          groups={GROUPS}
          onClose={() => setOpen(false)}
          onEdit={(id) => setLast(id || "keymap")}
          width={720}
        />
      </div>
    </Row>
  );
}
