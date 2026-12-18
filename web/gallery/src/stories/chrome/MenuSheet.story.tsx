import { MenuSheet } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["chrome/MenuSheet"];

export default function MenuSheetStory() {
  const [picked, setPicked] = createSignal("—");
  return (
    <Row caption={`every row kind · picked: ${picked()}`} align="start">
      <div style={{ position: "relative" }}>
        <MenuSheet
          title="edit"
          onSelect={setPicked}
          items={[
            { label: "Undo", shortcut: "Ctrl Z" },
            { label: "Redo", shortcut: "Ctrl ⇧ Z", disabled: true, reason: "Nothing to redo" },
            { separator: true },
            { label: "Snap to grid", checked: true },
            { label: "Local space", radio: true },
            { label: "World space" },
            { separator: true },
            { label: "Export as", submenu: [{ label: "PNG" }, { label: "SVG" }, { label: "PDF", disabled: true }] },
            { label: "Delete", shortcut: "Del", danger: true },
          ]}
        />
      </div>
    </Row>
  );
}
