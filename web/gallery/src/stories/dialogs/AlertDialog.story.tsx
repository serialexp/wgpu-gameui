import { AlertDialog } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Stage, Stages } from "./Stage.tsx";

export const claims = ["dialogs/AlertDialog"];

export default function AlertDialogStory() {
  // Open on load without focus (a dialog focusing on mount would scroll the gallery to it);
  // "Open again" reopens with focus, as the upstream card does.
  const [again, setAgain] = createSignal(false);
  const [open, setOpen] = createSignal({ error: true, info: true });
  const [log, setLog] = createSignal<Record<string, string>>({});
  const close = (k: "error" | "info", msg: string) => {
    setOpen((o) => ({ ...o, [k]: false }));
    setLog((l) => ({ ...l, [k]: msg }));
  };
  const reopen = (k: "error" | "info") => {
    setAgain(true);
    setOpen((o) => ({ ...o, [k]: true }));
  };
  return (
    <Row caption="inline · OK, Enter and Esc close · the detail is selectable" align="start">
      <Stages cols={2}>
        <Stage name="AlertDialog · error" closed={!open().error} msg={log().error} onReopen={() => reopen("error")}>
          <AlertDialog
            inline
            autoFocus={again()}
            tone="error"
            title="Couldn't open level"
            width={290}
            detail={"EBUSY: city_block_07.lvl\nlocked by pid 48213 (forge-editor)"}
            onClose={() => close("error", "→ dismissed")}
          >
            Another editor has this level open. Close it there, then try again.
          </AlertDialog>
        </Stage>
        <Stage name="AlertDialog · info" closed={!open().info} msg={log().info} onReopen={() => reopen("info")}>
          <AlertDialog
            inline
            autoFocus={again()}
            title="Bake finished"
            okLabel="Got it"
            width={290}
            onClose={() => close("info", "→ dismissed")}
          >
            Lightmaps for Level_01 are up to date.
          </AlertDialog>
        </Stage>
      </Stages>
    </Row>
  );
}
