import { Button, ListRow, ListSection, Thumb, TouchSheet } from "@aeolun/forge-solid";
import { createSignal, For, type JSX, Show } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Phone } from "./Phone.tsx";

export const claims = ["mobile/TouchSheet"];

const PROJECTS = ["agent-ui", "darwin-cross", "gothab", "lune"];
const PROVIDERS: [string, string, number][] = [
  ["Claude · Fable", "claude-fable-5[1m]", 22],
  ["Gothab · Sol", "gpt-5.6-terra", 315],
  ["Claude · Opus", "default", 75],
  ["Gothab · Luna", "gpt-6-luna", 230],
];

interface Step {
  project: string;
  step?: "project";
}

// The upstream lists card's two-step "New conversation" flow; both sheets start closed.
function Flow(props: { layout: "bottom" | "form"; safeTop: number }): JSX.Element {
  const [s, setS] = createSignal<Step | null>(null);
  return (
    <>
      <div style={{ padding: "16px" }}>
        <Button onClick={() => setS({ project: "gothab" })}>New conversation…</Button>
      </div>
      <Show when={s()}>
        {(cur) => (
          <TouchSheet
            open
            contained
            layout={props.layout}
            width={340}
            safeTop={props.safeTop}
            safeBottom={20}
            onClose={() => setS(null)}
            onBack={cur().step ? () => setS({ project: cur().project }) : undefined}
            title={cur().step ? "Project" : "New conversation"}
            subtitle={cur().step ? "studio-mbp" : undefined}
            trailing={cur().step ? [{ id: "r", glyph: "arrow-clockwise", label: "Reload projects" }] : []}
          >
            <Show
              when={cur().step}
              fallback={
                <>
                  <ListRow
                    leading={<Thumb size={22} name={cur().project} />}
                    title={cur().project}
                    subtitle={`~/Projects/${cur().project}`}
                    meta="Change"
                    trailing="chevron"
                    onClick={() => setS({ ...cur(), step: "project" })}
                  />
                  <ListSection variant="caption" title="Provider" caption="tap to start">
                    <For each={PROVIDERS}>
                      {([l, m, h]) => (
                        <ListRow
                          leading={<Thumb size={14} color={`oklch(0.66 0.11 ${h})`} />}
                          title={l}
                          meta={m}
                          onClick={() => setS(null)}
                        />
                      )}
                    </For>
                  </ListSection>
                </>
              }
            >
              <For each={PROJECTS}>
                {(p) => (
                  <ListRow
                    leading={<Thumb size={22} name={p} />}
                    title={p}
                    subtitle={`~/Projects/${p}`}
                    trailing={p === cur().project ? "check" : null}
                    onClick={() => setS({ project: p })}
                  />
                )}
              </For>
              <ListRow leading="folder-open" title="Browse…" trailing="chevron" onClick={() => {}} />
            </Show>
          </TouchSheet>
        )}
      </Show>
    </>
  );
}

export default function TouchSheetStory() {
  return (
    <Row caption='layout="bottom" on a phone · layout="form" on a tablet' align="start">
      <Phone height={600}>
        <Flow layout="bottom" safeTop={47} />
      </Phone>
      <Phone width={440} height={600}>
        <Flow layout="form" safeTop={0} />
      </Phone>
    </Row>
  );
}
