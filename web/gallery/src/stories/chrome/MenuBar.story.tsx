import { MenuBar } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["chrome/MenuBar"];

const MENUS = [
  {
    label: "File",
    items: [
      { label: "New Scene", shortcut: "Ctrl N" },
      { label: "Open…", shortcut: "Ctrl O" },
      { label: "Save", shortcut: "Ctrl S" },
      { separator: true },
      { label: "Export as", submenu: [{ label: "glTF" }, { label: "OBJ" }, { label: ".vox" }] },
      { separator: true },
      { label: "Quit", shortcut: "Ctrl Q" },
    ],
  },
  {
    label: "Edit",
    items: [
      { label: "Undo", shortcut: "Ctrl Z" },
      { label: "Redo", shortcut: "Ctrl ⇧ Z", disabled: true, reason: "Nothing to redo" },
      { separator: true },
      { label: "Snap to grid", checked: true },
    ],
  },
  { label: "View", items: [{ label: "Outliner", checked: true }, { label: "Console", checked: true }, { label: "Wireframe" }] },
  { label: "Help", items: [{ label: "Documentation" }, { label: "About Forge" }] },
];

export default function MenuBarStory() {
  const [picked, setPicked] = createSignal("—");
  return (
    <Row caption={`press a title, then hover across · picked: ${picked()}`} align="start">
      <div style={{ width: "640px", height: "220px", position: "relative" }}>
        <MenuBar menus={MENUS} document="Level_01.scene" dirty onSelect={(item, menu) => setPicked(`${menu} › ${item}`)} />
      </div>
    </Row>
  );
}
