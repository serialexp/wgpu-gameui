import { AppBar, ListRow, SegmentedTabs, SplitView } from "@aeolun/forge-solid";
import { createSignal, For, Show } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["mobile/SplitView"];

const ITEMS = ["Lighting baked", "Navmesh bake notes", "Fix gizmo snapping", "Refactor tile streaming"];

export default function SplitViewStory() {
  const [width, setWidth] = createSignal("820");
  const [pick, setPick] = createSignal<string | null>(null);
  return (
    <>
      <Row caption="container width (breakpoint 700)">
        <SegmentedTabs
          tabs={[
            { id: "820", label: "820 · side by side" },
            { id: "390", label: "390 · stacked" },
          ]}
          value={width()}
          onChange={setWidth}
        />
      </Row>
      <div
        data-density="touch"
        data-split-frame
        style={{
          width: `${width()}px`,
          "max-width": "100%",
          "box-sizing": "border-box",
          height: "360px",
          display: "flex",
          border: "1px solid var(--edge-hard)",
          "border-radius": "4px",
          overflow: "hidden",
          background: "var(--surface-app)",
        }}
      >
        <SplitView
          showDetail={pick() != null}
          masterWidth={300}
          master={
            <>
              <AppBar title="Notes" subtitle={`${ITEMS.length} items`} />
              <div style={{ flex: "1", overflow: "auto" }}>
                <For each={ITEMS}>
                  {(t) => <ListRow title={t} selected={pick() === t} trailing="chevron" onClick={() => setPick(t)} />}
                </For>
              </div>
            </>
          }
          // A ternary, not <Show>: SplitView tests `detail` for presence, and a <Show> element is always truthy.
          detail={
            pick() ? (
              <>
                <AppBar
                  title={pick() ?? ""}
                  leading={[{ id: "b", glyph: "caret-left", label: "Back", onClick: () => setPick(null) }]}
                />
                <div style={{ padding: "16px", color: "var(--ink-row)", "font-size": "14px" }}>
                  Detail for <b>{pick()}</b>.
                </div>
              </>
            ) : undefined
          }
          empty={
            <div style={{ margin: "auto", color: "var(--ink-caption)", "font-size": "13px" }}>Pick a note.</div>
          }
        />
      </div>
      <Show when={width() === "390"}>
        <p style={{ color: "var(--ink-dim)", "font-size": "11px", margin: "6px 0 0" }}>
          Stacked: the detail is pushed over the list; ‹ goes back.
        </p>
      </Show>
    </>
  );
}
