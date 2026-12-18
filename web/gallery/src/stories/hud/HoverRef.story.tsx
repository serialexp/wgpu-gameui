import { HoverRef, type HoverRefCard, HudGlassStyle, sx } from "@aeolun/forge-solid";
import { For, type JSX } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["hud/HoverRef"];

const CAP: JSX.CSSProperties = {
  "font-family": "var(--font-mono)",
  "font-size": "9px",
  "letter-spacing": "var(--track-caption)",
  "text-transform": "uppercase",
  color: "var(--ink-caption)",
};
const AGENT = "oklch(0.8 0.09 250)";
const ITEM = "oklch(0.82 0.1 75)";
const RES = "oklch(0.8 0.1 140)";
const BAD = "var(--danger-text)";

// Cards are built once; a body holding nested terms is a function, so each nested term is created
// inside the card that shows it (and holds that card open).
const OAK: HoverRefCard = {
  title: "Oak",
  subtitle: "Resource · Wood",
  icon: "tree",
  colour: RES,
  stats: [
    ["Stock", "1,240"],
    ["Hardness", "Medium"],
    ["Burn time", "2.5 h"],
  ],
  footer: "Felled from mature oaks. Slow to regrow.",
};
const Oak = () => (
  <HoverRef colour={RES} card={OAK}>
    oak
  </HoverRef>
);
const AXE: HoverRefCard = {
  title: "Hand axe",
  subtitle: "Tool · Main hand",
  icon: "axe",
  colour: ITEM,
  stats: [
    ["Chop speed", "+35%", "good"],
    ["Durability", "62 / 80"],
    ["Weight", "1.4 kg"],
  ],
  body: () => (
    <>
      Head of iron, handle of <Oak />. Lets the wielder fell trees and split logs.
    </>
  ),
};
const Axe = () => (
  <HoverRef colour={ITEM} card={AXE}>
    hand axe
  </HoverRef>
);
const MIRA: HoverRefCard = {
  title: "Mira Holt",
  subtitle: "Agent · Carpenter",
  icon: "user",
  colour: AGENT,
  meters: [
    { label: "Health", value: 82, max: 100, tone: "good", format: (v) => `${v} / 100` },
    { label: "Energy", value: 46, max: 255, low: 50, critical: 30 },
    { label: "Hunger", value: 180, max: 255, low: 50, critical: 40 },
  ],
  body: () => (
    <>
      Carrying a <Axe />. Lives in Cottage 3.
    </>
  ),
};
const Mira = () => (
  <HoverRef colour={AGENT} card={MIRA}>
    Mira Holt
  </HoverRef>
);
const TIRED: HoverRefCard = {
  title: "Exhausted",
  subtitle: "Mood · −12",
  icon: "moon",
  colour: BAD,
  stats: [
    ["Work speed", "−20%", "bad"],
    ["Expires", "when rested"],
  ],
  footer: "Energy fell below 30.",
};
const Tired = () => (
  <HoverRef colour={BAD} card={TIRED}>
    exhausted
  </HoverRef>
);
const LOG: [string, () => JSX.Element][] = [
  [
    "07:42",
    () => (
      <>
        <Mira /> picked up a <Axe /> from Stockpile 2.
      </>
    ),
  ],
  [
    "07:58",
    () => (
      <>
        <Mira /> felled an <Oak /> tree near Field 1 (+12 <Oak />
        ).
      </>
    ),
  ],
  [
    "09:15",
    () => (
      <>
        <Mira /> is <Tired /> and will stop working soon.
      </>
    ),
  ],
];
const LOG_BOX = sx(HudGlassStyle, { padding: "10px", display: "flex", flexDirection: "column", gap: "6px" });

export default function HoverRefStory() {
  return (
    <Row caption="HoverRef · hover a term, move into the card to reach nested terms · click or Enter pins, Esc closes" align="start">
      <div
        style={{
          width: "860px",
          display: "grid",
          "grid-template-columns": "minmax(0,1.3fr) minmax(0,1fr)",
          gap: "20px",
          "align-items": "start",
          color: "var(--ink-row)",
          "font-family": "var(--font-sans)",
          "font-size": "12px",
        }}
      >
        <div style={{ display: "flex", "flex-direction": "column", gap: "8px" }}>
          <span style={CAP}>Event log</span>
          <div style={LOG_BOX}>
            <For each={LOG}>
              {([t, line]) => (
                <div
                  style={{ display: "grid", "grid-template-columns": "38px minmax(0,1fr)", gap: "8px", "line-height": "18px" }}
                >
                  <span style={{ "font-family": "var(--font-mono)", "font-size": "10px", color: "var(--ink-dim)" }}>{t}</span>
                  <span style={{ "text-wrap": "pretty" }}>{line()}</span>
                </div>
              )}
            </For>
          </div>
        </div>
        <div style={{ display: "flex", "flex-direction": "column", gap: "8px" }}>
          <span style={CAP}>Codex prose</span>
          <p style={{ margin: "0", "line-height": "19px", color: "var(--ink-row)", "text-wrap": "pretty" }}>
            A <Axe /> doubles a woodcutter's output. Agents who work past dusk become <Tired />; give them a bed. Good{" "}
            <Oak /> is kept for furniture, the rest for fuel.
          </p>
          <span style={{ "font-size": "11px", color: "var(--ink-dim)" }}>
            Use one colour per kind of thing: agents blue, items amber, resources green, bad states in danger ink.
          </span>
        </div>
      </div>
    </Row>
  );
}
