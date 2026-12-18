import { type SpanTab, SpanTabs } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["layout/SpanTabs"];

const TABS: SpanTab[] = [
  { id: "chat", label: "Chat", glyph: "◫" },
  { id: "files", label: "Files", glyph: "▤", count: 12 },
  { id: "diff", label: "Diff", glyph: "±", dirty: true },
  { id: "logs", label: "Logs", glyph: "≡", disabled: true, reason: "No run yet" },
];

const frame = {
  "border-radius": "var(--radius)",
  border: "1px solid var(--edge-hard)",
  overflow: "hidden",
  background: "rgba(255,255,255,0.02)",
};

export default function SpanTabsStory() {
  const [a, setA] = createSignal("chat");
  const [b, setB] = createSignal("props");
  return (
    <div class="story-block" style={{ width: "420px" }}>
      <Caption>glyph · count · dirty · disabled (←/→ skip it)</Caption>
      <div style={frame}>
        <SpanTabs tabs={TABS} value={a()} onChange={setA} />
        <div
          style={{
            height: "60px",
            display: "flex",
            "align-items": "center",
            "justify-content": "center",
            "font-family": "var(--font-mono)",
            "font-size": "11px",
            color: "var(--ink-dim)",
          }}
        >
          {TABS.find((t) => t.id === a())?.label}
        </div>
      </div>
      <Caption>narrow strip · labels ellipsize</Caption>
      <div style={{ ...frame, width: "260px" }}>
        <SpanTabs
          value={b()}
          onChange={setB}
          tabs={[
            { id: "props", label: "Properties" },
            { id: "materials", label: "Materials" },
            { id: "lighting", label: "Lighting" },
          ]}
        />
      </div>
    </div>
  );
}
