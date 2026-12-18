import { StatBar } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Fields } from "../../storyKit.tsx";

export const claims = ["hud/StatBar"];

const health = (v: number) => `${v} / 100`;
const work = (v: number) => `${v} / 20`;

export default function StatBarStory() {
  const [thirst, setThirst] = createSignal(28);
  return (
    <>
      <Fields caption="Neutral → low → critical; tone overrides for meters where full is the point">
        <div style={{ width: "320px", display: "flex", "flex-direction": "column", gap: "3px" }}>
          <StatBar label="Hunger" value={180} max={255} low={50} critical={40} />
          <StatBar label="Energy" value={46} max={255} low={50} critical={30} />
          <StatBar label="Thirst" value={thirst()} max={255} low={50} critical={40} />
          <StatBar label="Health" value={82} max={100} tone="good" format={health} />
          <StatBar label="Work" value={12} max={20} tone="accent" format={work} />
          <StatBar label="Fraction" value={0.35} />
          <StatBar value={0.6} showValue={false} height={4} />
        </div>
      </Fields>
      <Fields caption="Drag to move Thirst through its thresholds">
        <input
          type="range"
          min="0"
          max="255"
          value={thirst()}
          onInput={(e) => setThirst(+e.currentTarget.value)}
          style={{ width: "320px", "accent-color": "var(--accent)" }}
        />
      </Fields>
    </>
  );
}
