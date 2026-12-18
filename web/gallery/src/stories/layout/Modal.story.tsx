import { Button, Modal, TextField } from "@aeolun/forge-solid";
import { createSignal, Show } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["layout/Modal"];

const stage = {
  position: "relative" as const,
  width: "380px",
  height: "220px",
  border: "1px solid var(--edge-hard)",
  "border-radius": "var(--radius)",
  background: "var(--surface-app)",
  display: "flex",
  "align-items": "center",
  "justify-content": "center",
};

export default function ModalStory() {
  // Both start closed: a modal open on mount would take focus (and scroll) on the gallery's load.
  const [warn, setWarn] = createSignal(false);
  const [rename, setRename] = createSignal(false);
  return (
    <Row caption="inline · open one: Tab is trapped, Esc closes, focus returns" align="start">
      <div style={stage}>
        <Button onClick={() => setWarn(true)}>Close level…</Button>
        <Show when={warn()}>
          <Modal
            inline
            tone="warn"
            role="alertdialog"
            title="Unsaved changes"
            onClose={() => setWarn(false)}
            actions={
              <>
                <Button onClick={() => setWarn(false)}>Cancel</Button>
                <span data-autofocus>
                  <Button variant="primary" onClick={() => setWarn(false)}>
                    Save
                  </Button>
                </span>
              </>
            }
          >
            Level_01.scene has 3 unsaved changes.
          </Modal>
        </Show>
      </div>
      <div style={stage}>
        <Button onClick={() => setRename(true)}>Rename…</Button>
        <Show when={rename()}>
          <Modal
            inline
            dismissOnBackdrop
            width={260}
            title="Rename prop"
            onClose={() => setRename(false)}
            actions={
              <>
                <Button onClick={() => setRename(false)}>Cancel</Button>
                <Button variant="primary" onClick={() => setRename(false)}>
                  Rename
                </Button>
              </>
            }
          >
            <span data-autofocus>
              <TextField label="Name" defaultValue="Lamp_01" />
            </span>
          </Modal>
        </Show>
      </div>
    </Row>
  );
}
