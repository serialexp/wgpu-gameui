import { Badge, type BadgeTone } from "@aeolun/forge-solid";
import { For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["feedback/Badge"];

const TONES: BadgeTone[] = ["draft", "baked", "stale", "error", "live"];

export default function BadgeStory() {
  return (
    <>
      <Row caption="tone">
        <For each={TONES}>{(t) => <Badge tone={t}>{t}</Badge>}</For>
        <Badge tone="stale" icon="▲">
          2 warnings
        </Badge>
      </Row>
      <Row caption="hue · identity chips">
        <Badge hue={290}>claude · opus</Badge>
        <Badge hue={200}>forge-editor</Badge>
        <Badge hue={145}>ci · main</Badge>
        <Badge hue={25}>hotfix</Badge>
      </Row>
      <Row caption="in a row">
        <div
          style={{
            width: "360px",
            display: "flex",
            "align-items": "center",
            gap: "7px",
            height: "22px",
            padding: "0 8px",
            "border-radius": "var(--radius)",
            background: "var(--well-deep)",
            border: "1px solid var(--edge-hard)",
            "box-shadow": "var(--well-inset-tall)",
          }}
        >
          <span style={{ flex: "1", "font-size": "var(--text-menu)", color: "var(--ink-title)" }}>Fix gizmo snapping</span>
          <Badge hue={290}>claude · opus</Badge>
          <Badge tone="live">live</Badge>
        </div>
      </Row>
    </>
  );
}
