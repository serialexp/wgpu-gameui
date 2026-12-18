import { Key, UndoHistory, type UndoStep } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["chrome/UndoHistory"];

const NOW = Date.now();
const SEED: UndoStep[] = [
  { id: "1", label: "Move", glyph: "arrows-out-cardinal", target: "Bridge_A", summary: "+2.50 m X", t: NOW - 600_000, n: 4 },
  { id: "2", label: "Rename", target: "Bridge_A", summary: "→ Bridge_Main", t: NOW - 420_000 },
  { id: "3", label: "Paint Tiles", glyph: "paint-brush", target: "Ground", summary: "36 tiles", t: NOW - 240_000, n: 12 },
  { id: "4", label: "Duplicate", target: "3 objects", t: NOW - 90_000 },
  { id: "5", label: "Delete", target: "Rock_07", t: NOW - 20_000 },
];

export default function UndoHistoryStory() {
  const [steps, setSteps] = createSignal(SEED);
  const [index, setIndex] = createSignal(4);
  const [savedAt, setSavedAt] = createSignal<number | null>(2);
  let next = 6;
  const edit = () => {
    // A new edit drops the redo tail; the saved point goes with it if it was there.
    const kept = steps().slice(0, index());
    setSteps([...kept, { id: String(next), label: "Nudge", target: "Camera_01", summary: "+0.1 m Y", t: Date.now() }]);
    next++;
    if ((savedAt() ?? 0) > index()) setSavedAt(null);
    setIndex(kept.length + 1);
  };
  const big = Array.from({ length: 10_000 }, (_, i) => ({ id: `b${i}`, label: "Nudge", target: `Object_${i}`, summary: "+0.1 m" }));
  const [bigAt, setBigAt] = createSignal(9_000);
  return (
    <>
      <Row caption="click a row or focus and ↑/↓ · new edits drop the redo tail" align="start">
        <div style={{ display: "flex", "flex-direction": "column", gap: "6px" }}>
          <div style={{ display: "flex", gap: "6px" }}>
            <Key pad="2px 8px" fontSize={10} onClick={edit}>
              New edit
            </Key>
            <Key pad="2px 8px" fontSize={10} onClick={() => setSavedAt(index())}>
              Save
            </Key>
          </div>
          <div style={{ width: "300px" }}>
            <UndoHistory
              steps={steps()}
              index={index()}
              savedAt={savedAt()}
              onJump={setIndex}
              onClear={() => {
                setSteps([]);
                setIndex(0);
                setSavedAt(null);
              }}
              base="Opened Level_01.scene"
              height={220}
            />
          </div>
        </div>
        <div style={{ width: "300px" }}>
          <UndoHistory steps={big} index={bigAt()} onJump={setBigAt} height={220} base="10 000 steps · virtualised" />
        </div>
      </Row>
    </>
  );
}
