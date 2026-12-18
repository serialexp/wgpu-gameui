import { Waffle, type WaffleSegment } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["data/Waffle"];

const CONTEXT: WaffleSegment[] = [
  { id: "sys", label: "System prompt", value: 12_400, color: "oklch(0.7 0.1 260)" },
  { id: "tools", label: "Tool definitions", value: 18_900, color: "oklch(0.7 0.1 200)" },
  { id: "msgs", label: "Messages", value: 61_300, color: "oklch(0.72 0.11 140)" },
  { id: "files", label: "Attached files", value: 27_500, color: "oklch(0.74 0.11 70)" },
];

const k = (v: number) => `${(v / 1000).toFixed(1)}k`;

export default function WaffleStory() {
  const [hot, setHot] = createSignal<string | null>(null);
  return (
    <div class="story-row story-row-start" style={{ gap: "32px" }}>
      <div class="story-block" style={{ width: "260px" }}>
        <Caption>context window · 200k total · free cells are sockets</Caption>
        <Waffle segments={CONTEXT} total={200_000} format={k} />
      </div>
      <div class="story-block" style={{ width: "220px" }}>
        <Caption>{`controlled hover: ${hot() ?? "none"} · 40 cells, 8 columns`}</Caption>
        <Waffle segments={CONTEXT} cells={40} columns={8} cell={16} hovered={hot()} onHover={setHot} format={k} />
      </div>
    </div>
  );
}
