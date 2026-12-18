import { SelectionMarquee } from "@aeolun/forge-solid";
import { createSignal, Show } from "solid-js";
import { Row, stage } from "../../storyKit.tsx";

export const claims = ["viewport/SelectionMarquee"];

type Box = { x0: number; y0: number; x1: number; y1: number; mode: "replace" | "add" | "subtract" };

export default function SelectionMarqueeStory() {
  const [box, setBox] = createSignal<Box | null>(null);
  const down = (e: MouseEvent & { currentTarget: HTMLDivElement }) => {
    const r = e.currentTarget.getBoundingClientRect();
    const mode = e.shiftKey ? "add" : e.ctrlKey || e.metaKey ? "subtract" : "replace";
    const x0 = e.clientX - r.left;
    const y0 = e.clientY - r.top;
    setBox({ x0, y0, x1: x0, y1: y0, mode });
    const move = (ev: MouseEvent) => setBox((b) => b && { ...b, x1: ev.clientX - r.left, y1: ev.clientY - r.top });
    const up = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      setBox(null);
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };
  const count = (b: Box) => Math.floor((Math.abs(b.x1 - b.x0) * Math.abs(b.y1 - b.y0)) / 4000);
  return (
    <>
      <Row caption="Replace · add (⇧) · subtract (Ctrl, dashed) · the badge follows the dragged corner">
        <div style={stage(640, 160)}>
          <SelectionMarquee x0={20} y0={30} x1={180} y1={120} count={1} />
          <SelectionMarquee x0={240} y0={30} x1={400} y1={110} mode="add" count={4} />
          <SelectionMarquee x0={600} y0={130} x1={460} y1={40} mode="subtract" />
        </div>
      </Row>
      <Row caption="Drag to draw one (⇧ adds, Ctrl subtracts)">
        <div style={{ ...stage(640, 200), cursor: "crosshair" }} onMouseDown={down}>
          <Show when={box()}>{(b) => <SelectionMarquee {...b()} count={count(b())} />}</Show>
        </div>
      </Row>
    </>
  );
}
