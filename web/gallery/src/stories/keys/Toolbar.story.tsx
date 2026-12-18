import { Toolbar } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["keys/Toolbar"];

const TOOLS = [
  { id: "select", glyph: "⌖", title: "Select" },
  { id: "move", glyph: "✥", title: "Move" },
  { id: "rotate", glyph: "⟳", title: "Rotate" },
  { id: "scale", glyph: "⤢", title: "Scale" },
  { id: "s", separator: true },
  { id: "paint", glyph: "✎", title: "Paint" },
  { id: "erase", glyph: "⌫", title: "Erase" },
];

const RAIL = [
  { id: "cursor", glyph: "cursor", title: "Cursor" },
  { id: "hand", glyph: "hand", title: "Pan" },
  { id: "s", separator: true },
  { id: "pen", glyph: "pen-nib", title: "Pen" },
];

export default function ToolbarStory() {
  const [tool, setTool] = createSignal("move");
  const [rail, setRail] = createSignal("pen");
  return (
    <>
      <Row caption="horizontal">
        <Toolbar value={tool()} onChange={setTool} tools={TOOLS} />
      </Row>
      <Row caption="vertical · latch tone · Phosphor glyphs" align="start">
        <Toolbar vertical tone="latch" value={rail()} onChange={setRail} tools={RAIL} />
      </Row>
    </>
  );
}
