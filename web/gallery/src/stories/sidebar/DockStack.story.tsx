import {
  DockPanel,
  DockSection,
  DockStack,
  EmptyState,
  IconKey,
  ListView,
  SearchField,
  StatusBar,
  Tree,
  type TreeNode,
} from "@aeolun/forge-solid";
import { createMemo, createSignal, Show } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["sidebar/DockStack", "sidebar/DockSection"];

const NAMES = [
  "LuaJIT",
  "agent-ui",
  "citybuilder",
  "claude-code-ui",
  "codex-adventure",
  "cool-rust-terminal",
  "cross-notifier",
  "diffusion",
  "gothab",
  "gpuix",
  "hexlab",
  "lumen-cli",
  "pixel-forge",
];
const SESSIONS = [
  { id: "a", label: "Fix websocket reconnect loop", sub: "01a01043 · 38 msgs", meta: "2h" },
  { id: "b", label: "Session list virtualisation", sub: "01a01043 · 12 msgs", meta: "5h" },
  { id: "c", label: "Add dark scrollbar to composer", sub: "01a0106b · 21 msgs", meta: "1d" },
  { id: "d", label: "Tauri build fails on Fedora", sub: "3b504918 · 64 msgs", meta: "2d" },
  { id: "e", label: "Refactor project scanner", sub: "41893117 · 9 msgs", meta: "3d" },
  { id: "f", label: "Keyboard shortcuts pass", sub: "6bf59417 · 17 msgs", meta: "6d" },
  { id: "g", label: "Initial scaffold", sub: "6f4898cb · 5 msgs", meta: "2w" },
];
const dir = (id: string, label: string, kids: TreeNode[]): TreeNode => ({ id, label, glyph: "▤", children: kids });
const file = (id: string, label: string): TreeNode => ({ id, label, glyph: "◧" });
const FS: TreeNode[] = [
  dir("home", "bart", [
    dir(
      "p",
      "Projects",
      NAMES.slice(0, 6).map((n) =>
        n === "claude-code-ui"
          ? dir(`p/${n}`, n, [
              dir(`p/${n}/src`, "src", []),
              dir(`p/${n}/src-tauri`, "src-tauri", []),
              file(`p/${n}/pkg`, "package.json"),
              file(`p/${n}/readme`, "README.md"),
            ])
          : dir(`p/${n}`, n, []),
      ),
    ),
    dir("dl", "Downloads", []),
    dir("doc", "Documents", []),
    dir("cfg", ".config", []),
  ]),
];
const filt = (list: TreeNode[], s: string): TreeNode[] =>
  !s
    ? list
    : list
        .map((n): TreeNode | null => {
          const kids = n.children ? filt(n.children, s) : null;
          return n.label.toLowerCase().includes(s.toLowerCase()) || kids?.length ? { ...n, children: kids ?? n.children } : null;
        })
        .filter((n): n is TreeNode => n !== null);
const OPEN_ALL = { home: true, p: true, "p/claude-code-ui": true };

export default function DockStackStory() {
  const [tab, setTab] = createSignal("projects");
  const [qp, setQp] = createSignal("");
  const [qd, setQd] = createSignal("");
  const [proj, setProj] = createSignal("claude-code-ui");
  const [sess, setSess] = createSignal<string | undefined>(undefined);
  const [node, setNode] = createSignal("p/claude-code-ui");
  const projects = createMemo(() =>
    NAMES.filter((n) => n.toLowerCase().includes(qp().toLowerCase())).map((n) => ({ id: n, label: n, glyph: "▣" })),
  );
  const tree = createMemo(() => filt(FS, qd()));
  const cur = () => SESSIONS.find((s) => s.id === sess());
  const path = () =>
    tab() === "disk" ? `~/${node().replace(/^p\//, "Projects/").replace(/^home$/, "")}` : `~/Projects/${proj()}`;
  return (
    <Row caption="two weighted sections share the height · drag the splitter · click a header to collapse · Disk tab: one section" align="start">
      <div style={{ width: "640px", height: "500px", display: "flex", "flex-direction": "column" }}>
        <div style={{ flex: 1, "min-height": 0, display: "flex" }}>
          <DockPanel
            width={244}
            tabs={[
              { id: "projects", label: "Projects", count: NAMES.length },
              { id: "disk", label: "Disk" },
            ]}
            value={tab()}
            onTab={setTab}
            onClose={() => {}}
            style={{ "border-right": "1px solid rgba(0,0,0,0.7)" }}
          >
            <Show
              when={tab() === "projects"}
              fallback={
                <DockStack>
                  <DockSection
                    title="Home"
                    toolbar={<SearchField value={qd()} onChange={setQd} placeholder="Search ~/" />}
                    actions={<IconKey glyph="⌂" size={17} tone="ghost" title="Go to home" />}
                  >
                    <div style={{ flex: 1, "min-height": 0, "overflow-y": "auto", "scrollbar-width": "none", "padding-top": "2px" }}>
                      <Show
                        when={tree().length}
                        fallback={<EmptyState glyph="⌕" title={`Nothing matches “${qd()}”`} height={120} />}
                      >
                        <Tree
                          visibility={false}
                          nodes={tree()}
                          selected={node()}
                          onSelect={setNode}
                          defaultOpen={qd() ? { home: true, p: true } : OPEN_ALL}
                        />
                      </Show>
                    </div>
                  </DockSection>
                </DockStack>
              }
            >
              <DockStack>
                <DockSection
                  title="Projects"
                  count={projects().length}
                  weight={1}
                  toolbar={<SearchField value={qp()} onChange={setQp} placeholder="Search projects…" />}
                  actions={<IconKey glyph="⟳" size={17} tone="ghost" title="Rescan" />}
                >
                  <ListView
                    items={projects()}
                    selected={proj()}
                    onSelect={setProj}
                    highlight={qp()}
                    empty={`No projects match “${qp()}”`}
                  />
                </DockSection>
                <DockSection
                  title="Sessions"
                  count={SESSIONS.length}
                  weight={1.3}
                  actions={<IconKey glyph="+" size={17} tone="ghost" title="New session" />}
                >
                  <ListView twoLine items={SESSIONS} selected={sess()} onSelect={setSess} />
                </DockSection>
              </DockStack>
            </Show>
          </DockPanel>
          <div
            style={{
              flex: 1,
              "min-width": 0,
              display: "flex",
              "flex-direction": "column",
              "justify-content": "center",
              background: "var(--surface-app)",
            }}
          >
            <Show
              when={cur()}
              fallback={<EmptyState glyph="◫" title="No session selected" hint="Pick a session, or start a new one with +" />}
            >
              {(c) => (
                <div style={{ padding: "20px", display: "flex", "flex-direction": "column", gap: "6px" }}>
                  <span style={{ "font-size": "12.5px", "font-weight": 600, color: "var(--ink-value)" }}>{c().label}</span>
                  <span style={{ "font-family": "var(--font-mono)", "font-size": "10px", color: "var(--ink-caption)" }}>
                    {proj()} · {c().sub}
                  </span>
                </div>
              )}
            </Show>
          </div>
        </div>
        <StatusBar zones={[<span style={{ "font-family": "var(--font-mono)" }}>{path()}</span>]} right={["connected"]} />
      </div>
    </Row>
  );
}
