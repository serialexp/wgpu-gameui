import { Button, Toast, type ToastTone } from "@aeolun/forge-solid";
import { createSignal, For, Show } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["feedback/Toast"];

const TOASTS: { tone: ToastTone; title: string; body?: string }[] = [
  { tone: "info", title: "Level saved", body: "Level_01.scene · 2.4 MB" },
  { tone: "ok", title: "Export finished", body: "12 meshes, 3 lightmaps written to /build" },
  { tone: "warn", title: "Autosave skipped", body: "The level is read-only." },
  { tone: "error", title: "Bake failed" },
];

export default function ToastStory() {
  const [open, setOpen] = createSignal(TOASTS.map(() => true));
  const close = (i: number) => setOpen(open().map((o, j) => (j === i ? false : o)));
  return (
    <div class="story-block" style={{ width: "320px", gap: "9px" }}>
      <Caption>info · ok · warn · error (no body)</Caption>
      <For each={TOASTS}>
        {(t, i) => (
          <Show when={open()[i()]}>
            <Toast tone={t.tone} title={t.title} body={t.body} onClose={() => close(i())} />
          </Show>
        )}
      </For>
      <Show when={open().some((o) => !o)}>
        <Button onClick={() => setOpen(TOASTS.map(() => true))}>Show all</Button>
      </Show>
    </div>
  );
}
