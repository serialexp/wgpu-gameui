import { Button, Popover, Slider, Switch } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["layout/Popover"];

const label = {
  "font-family": "var(--font-mono)",
  "font-size": "9px",
  "letter-spacing": "0.1em",
  "text-transform": "uppercase",
  color: "var(--ink-label)",
};

export default function PopoverStory() {
  const [shadows, setShadows] = createSignal(true);
  const [open, setOpen] = createSignal(true);
  return (
    <Row caption="titled with close · untitled" align="start">
      <div style={{ "padding-top": "6px", "min-height": "110px" }}>
        {open() ? (
          <Popover title="Sun" onClose={() => setOpen(false)}>
            <div style={{ display: "flex", "align-items": "center", "justify-content": "space-between" }}>
              <span style={label}>Shadows</span>
              <Switch on={shadows()} onChange={setShadows} />
            </div>
            <Slider label="Intensity" value={0.7} />
          </Popover>
        ) : (
          <Button onClick={() => setOpen(true)}>Reopen</Button>
        )}
      </div>
      <div style={{ "padding-top": "6px" }}>
        <Popover width={160}>
          <span style={{ "font-size": "11px", color: "var(--ink-muted)" }}>Lighter than a modal.</span>
        </Popover>
      </div>
    </Row>
  );
}
