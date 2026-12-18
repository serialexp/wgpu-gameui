import { PromptDialog } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Stage, Stages } from "./Stage.tsx";

export const claims = ["dialogs/PromptDialog"];

const layers = ["Terrain", "Props", "Lighting"];

export default function PromptDialogStory() {
  // Open on load without focus; "Open again" reopens with focus, as the upstream card does.
  const [again, setAgain] = createSignal(false);
  const [open, setOpen] = createSignal(true);
  const [log, setLog] = createSignal("");
  const close = (msg: string) => {
    setOpen(false);
    setLog(msg);
  };
  return (
    <Row caption="inline · validated as you type · Enter submits · try “Terrain”" align="start">
      <Stages cols={2}>
        <Stage
          name="PromptDialog · validated"
          closed={!open()}
          msg={log()}
          onReopen={() => {
            setAgain(true);
            setOpen(true);
          }}
        >
          <PromptDialog
            inline
            autoFocus={again()}
            title="Rename layer"
            label="Name"
            defaultValue="Props"
            okLabel="Rename"
            width={290}
            description="Scripts that look this layer up by name will need updating."
            hint="Shown in the outliner and layer menus."
            validate={(v) =>
              v.trim() !== "Props" && layers.includes(v.trim())
                ? "A layer with that name already exists"
                : /[/\\]/.test(v)
                  ? "Names can't contain / or \\"
                  : null
            }
            onSubmit={(v) => close(`→ renamed to “${v}”`)}
            onCancel={() => close("→ cancelled")}
          />
        </Stage>
      </Stages>
    </Row>
  );
}
