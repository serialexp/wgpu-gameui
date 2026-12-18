import { StatusBar, StatusDetail } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["chrome/StatusBar"];

export default function StatusBarStory() {
  const [docks, setDocks] = createSignal<Record<string, boolean>>({ left: true, bottom: true, right: false });
  const toggle = (id: string) => setDocks((d) => ({ ...d, [id]: !d[id] }));
  return (
    <Row caption="dock toggles · plain zones · zones with drop-ups" align="start">
      <div style={{ width: "680px", "padding-top": "170px" }}>
        <StatusBar
          toggles={[
            { id: "left", glyph: "◧", on: docks().left },
            { id: "bottom", glyph: "▤", on: docks().bottom },
            { id: "right", glyph: "◨", on: docks().right },
          ]}
          onToggle={toggle}
          zones={[
            "Level_01.scene",
            "3 selected",
            {
              id: "conn",
              content: "● connected",
              detail: (
                <StatusDetail
                  title="Connection"
                  rows={[
                    { label: "host", value: "forge.local:7788", selectable: true },
                    { label: "latency", value: "4 ms", tone: "ok" },
                  ]}
                />
              ),
            },
          ]}
          right={[
            {
              id: "fps",
              content: "60 fps",
              detail: <StatusDetail title="Frame time" spark={[12, 14, 13, 18, 15, 22, 14, 13]} budget={16.7} sparkUnit=" ms" />,
            },
            "x 12.40  y 3.00",
          ]}
        />
      </div>
    </Row>
  );
}
