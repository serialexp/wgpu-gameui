import { ConfirmDialog } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Stage, Stages } from "./Stage.tsx";

export const claims = ["dialogs/ConfirmDialog"];

type K = "del" | "save";

export default function ConfirmDialogStory() {
  // Open on load without focus; "Open again" reopens with focus, as the upstream card does.
  const [again, setAgain] = createSignal(false);
  const [open, setOpen] = createSignal({ del: true, save: true });
  const [log, setLog] = createSignal<Partial<Record<K, string>>>({});
  const close = (k: K, msg: string) => {
    setOpen((o) => ({ ...o, [k]: false }));
    setLog((l) => ({ ...l, [k]: msg }));
  };
  const reopen = (k: K) => {
    setAgain(true);
    setOpen((o) => ({ ...o, [k]: true }));
  };
  return (
    <Row caption="inline · destructive focuses Cancel · Esc cancels" align="start">
      <Stages cols={2}>
        <Stage name="ConfirmDialog · destructive" closed={!open().del} msg={log().del} onReopen={() => reopen("del")}>
          <ConfirmDialog
            inline
            autoFocus={again()}
            destructive
            title="Delete 3 prefabs?"
            confirmLabel="Delete"
            dontAskLabel="Don't ask again"
            width={300}
            onConfirm={(s) => close("del", `→ deleted${s ? " · won't ask" : ""}`)}
            onCancel={() => close("del", "→ cancelled")}
          >
            Instances in open levels become unlinked meshes. This can't be undone.
          </ConfirmDialog>
        </Stage>
        <Stage name="ConfirmDialog · third way" closed={!open().save} msg={log().save} onReopen={() => reopen("save")}>
          <ConfirmDialog
            inline
            autoFocus={again()}
            title="Save changes to Level_01?"
            confirmLabel="Save"
            altLabel="Don't Save"
            width={340}
            onConfirm={() => close("save", "→ saved")}
            onAlt={() => close("save", "→ discarded")}
            onCancel={() => close("save", "→ cancelled")}
          >
            Your changes will be lost if you don't save them.
          </ConfirmDialog>
        </Stage>
      </Stages>
    </Row>
  );
}
