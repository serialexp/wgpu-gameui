import { Key, Panel, Switch } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["layout/Panel"];

const row = { display: "flex", "align-items": "center", "justify-content": "space-between" };
const label = { "font-size": "11px", color: "var(--ink-muted)" };

export default function PanelStory() {
  return (
    <Row caption="caption with aside · bare" align="start">
      <Panel
        title="Lighting"
        aside={
          <Key tone="ghost" size={15} pad="0">
            ⋯
          </Key>
        }
        style={{ width: "240px" }}
      >
        <div style={row}>
          <span style={label}>Shadows</span>
          <Switch on />
        </div>
        <div style={row}>
          <span style={label}>Ambient occlusion</span>
          <Switch />
        </div>
      </Panel>
      <Panel style={{ width: "200px" }}>
        <span style={{ "font-size": "11px", color: "var(--ink-muted)" }}>A panel without a caption.</span>
      </Panel>
    </Row>
  );
}
