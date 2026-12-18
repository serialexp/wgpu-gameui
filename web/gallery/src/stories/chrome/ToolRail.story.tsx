import { dockFlow, type RailEdge, type RailTool, ToolRail } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["chrome/ToolRail"];

const TOOLS: RailTool[] = [
  { id: "select", glyph: "cursor", label: "Select", shortcut: "Q" },
  { id: "move", glyph: "arrows-out-cardinal", label: "Move", shortcut: "W" },
  { id: "rotate", glyph: "arrows-clockwise", label: "Rotate", shortcut: "E" },
  { id: "scale", glyph: "arrows-out", label: "Scale", shortcut: "R" },
  { id: "sep", separator: true },
  { id: "paint", glyph: "paint-brush", label: "Paint", shortcut: "B", disabled: true },
  { id: "sep2", separator: true },
  { id: "snap", glyph: "magnet", label: "Snap", shortcut: "S", toggle: true },
];

export default function ToolRailStory() {
  const [tool, setTool] = createSignal("move");
  const [toggles, setToggles] = createSignal<Record<string, boolean>>({ snap: true });
  const [edge, setEdge] = createSignal<RailEdge>("left");
  return (
    <Row caption={`drag the grip to another edge · ${edge()} · tool: ${tool()}`} align="start">
      <div
        style={{
          position: "relative",
          width: "560px",
          height: "320px",
          display: "flex",
          "flex-direction": dockFlow(edge()),
          background: "var(--well-deep)",
          border: "1px solid var(--edge-hard)",
          "border-radius": "var(--radius)",
          overflow: "hidden",
        }}
      >
        <ToolRail
          tools={TOOLS}
          value={tool()}
          onChange={setTool}
          toggles={toggles()}
          onToggle={(id, on) => setToggles((t) => ({ ...t, [id]: on }))}
          edge={edge()}
          onEdgeChange={setEdge}
        />
        <div style={{ flex: "1", display: "flex", "align-items": "center", "justify-content": "center", color: "var(--ink-dim)", "font-size": "11px" }}>
          viewport
        </div>
      </div>
    </Row>
  );
}
