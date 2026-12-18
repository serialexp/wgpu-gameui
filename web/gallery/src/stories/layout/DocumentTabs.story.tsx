import { DocumentTabs } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["layout/DocumentTabs"];

const DOCS = [
  { id: "a", label: "Level_01.scene", dirty: true },
  { id: "b", label: "water.wgsl" },
  { id: "c", label: "Sun.light" },
];

export default function DocumentTabsStory() {
  const [docs, setDocs] = createSignal(DOCS);
  const [doc, setDoc] = createSignal("a");
  const close = (id: string) => {
    const rest = docs().filter((d) => d.id !== id);
    setDocs(rest.length ? rest : DOCS);
    if (doc() === id || !rest.length) setDoc((rest.length ? rest : DOCS)[0].id);
  };
  return (
    <div class="story-block" style={{ width: "380px" }}>
      <Caption>dirty dot turns into × on hover</Caption>
      <DocumentTabs docs={docs()} value={doc()} onChange={setDoc} onClose={close}>
        <div
          style={{
            height: "40px",
            display: "flex",
            "align-items": "center",
            "justify-content": "center",
            "font-family": "var(--font-mono)",
            "font-size": "11px",
            color: "var(--ink-dim)",
          }}
        >
          {docs().find((d) => d.id === doc())?.label}
        </div>
      </DocumentTabs>
    </div>
  );
}
