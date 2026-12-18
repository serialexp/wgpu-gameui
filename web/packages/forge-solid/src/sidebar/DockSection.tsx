// Port of components/sidebar/DockSection.jsx (Forge DS snapshot 1797569150-6948).
//
// A titled section inside a dock. The header is a raised 22px bar with a two-line top edge, so
// sections read as separate stacked panes even when their bodies are both lists.
// Optional `toolbar` sits under the header in a recessed strip (search, scope, filters).
//
// Deviation: upstream's DockStack reads its children's props and clones them with `collapsed`,
// `first` and `onToggle`. Solid components cannot be cloned, so inside a DockStack a section
// registers itself through context instead: it renders its own stack wrapper (flex by weight) and
// keeps its weight and collapsed state there. The stack orders the wrappers and puts splitters
// between them. Outside a stack it renders exactly as upstream, driven by its own props.

import {
  type Accessor,
  children,
  createContext,
  createSignal,
  type JSX,
  mergeProps,
  type Setter,
  Show,
  untrack,
  useContext,
} from "solid-js";
import { sx } from "../foundation/sx.ts";

/** Titled, collapsible pane stacked inside a dock — raised 22px header bar, optional recessed toolbar strip. */
export interface DockSectionProps {
  title: JSX.Element;
  /** Mono count after the title. */
  count?: JSX.Element;
  /** Right-aligned header keys (IconKey size 17, tone ghost). Clicks don't toggle. */
  actions?: JSX.Element;
  /** Recessed strip under the header: search, scope, filters. */
  toolbar?: JSX.Element;
  children?: JSX.Element;
  /** Supplied by DockStack. */
  collapsed?: boolean;
  onToggle?: () => void;
  /** Supplied by DockStack — drops the top edge on the first section. */
  first?: boolean;
  /** Body scrolls itself (for non-list content). Lists scroll inside ListView. */
  scroll?: boolean;
  /** 10/14px body padding for form content. */
  pad?: boolean;
  /** DockStack: initial share of free height. Default 1. */
  weight?: number;
  /** DockStack: size to content instead of sharing height. */
  fixed?: boolean;
  /** DockStack: min body height in px while expanded. Default 66. */
  minHeight?: number;
  defaultCollapsed?: boolean;
}

/** One section's place in a DockStack. */
export interface DockStackEntry {
  /** The wrapper the stack lays out. */
  el: HTMLDivElement;
  weight: Accessor<number>;
  setWeight: Setter<number>;
  collapsed: Accessor<boolean>;
  fixed: () => boolean;
  /** Min body height (px) while expanded. */
  minBody: () => number;
}

/** True when the entry shares the stack's height (expanded and not fixed). */
export const dockGrows = (e: DockStackEntry | undefined) => !!e && !e.collapsed() && !e.fixed();

export interface DockStackApi {
  register: (entry: DockStackEntry) => void;
  /** Position of the entry among the stack's sections, -1 before the stack has laid it out. */
  indexOf: (entry: DockStackEntry) => number;
}

export const DockStackContext = createContext<DockStackApi | null>(null);

interface SectionState {
  collapsed: () => boolean;
  first: () => boolean;
  onToggle?: () => void;
}

function SectionBody(props: DockSectionProps & { state: SectionState }): JSX.Element {
  const [h, setH] = createSignal(false);
  const collapsed = () => props.state.collapsed();
  const count = children(() => props.count);
  return (
    <div style={sx({ display: "flex", flexDirection: "column", height: "100%", minHeight: 0 })}>
      <div
        data-dock-section-header
        onClick={() => props.state.onToggle?.()}
        onMouseEnter={() => setH(true)}
        onMouseLeave={() => setH(false)}
        style={sx({
          flex: "none",
          display: "flex",
          alignItems: "center",
          gap: "6px",
          height: "22px",
          padding: "0 4px 0 7px",
          boxSizing: "border-box",
          cursor: props.state.onToggle ? "pointer" : "default",
          userSelect: "none",
          background: h()
            ? "linear-gradient(180deg, rgba(255,255,255,0.08), rgba(255,255,255,0.025))"
            : "linear-gradient(180deg, rgba(255,255,255,0.055), rgba(255,255,255,0.015))",
          borderTop: props.state.first() ? "none" : "1px solid #0a0b0d",
          borderBottom: collapsed() ? "none" : "1px solid rgba(0,0,0,0.6)",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.07)",
        })}
      >
        <span
          style={sx({
            width: "8px",
            fontSize: "7px",
            color: "var(--ink-body-2)",
            display: "inline-block",
            transform: collapsed() ? "rotate(-90deg)" : "none",
          })}
        >
          ▾
        </span>
        <span
          style={sx({
            fontFamily: "var(--font-mono)",
            fontSize: "var(--text-caption)",
            letterSpacing: "var(--track-section)",
            textTransform: "uppercase",
            color: h() ? "var(--ink-2)" : "var(--ink-glyph)",
            textShadow: "var(--carve)",
            whiteSpace: "nowrap",
          })}
        >
          {props.title}
        </span>
        {count() != null ? (
          <span style={sx({ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", color: "var(--ink-dim)" })}>
            {count()}
          </span>
        ) : null}
        <span
          onClick={(e) => e.stopPropagation()}
          style={sx({ marginLeft: "auto", display: "flex", alignItems: "center", gap: "2px" })}
        >
          {props.actions}
        </span>
      </div>
      <Show when={!collapsed()}>
        <Content {...props} />
      </Show>
    </div>
  );
}

// The toolbar and body, mounted while the section is expanded (as upstream, which unmounts them).
function Content(props: DockSectionProps): JSX.Element {
  const toolbar = children(() => props.toolbar);
  return (
    <>
      {toolbar() ? (
        <div
          style={sx({
            flex: "none",
            display: "flex",
            flexDirection: "column",
            gap: "5px",
            padding: "6px",
            background: "rgba(0,0,0,0.14)",
            borderBottom: "1px solid rgba(0,0,0,0.5)",
            boxShadow: "inset 0 -1px 0 rgba(255,255,255,0.035)",
          })}
        >
          {toolbar()}
        </div>
      ) : null}
      <div
        style={sx({
          flex: 1,
          minHeight: 0,
          overflowY: props.scroll ? "auto" : "hidden",
          scrollbarWidth: "none",
          padding: props.pad ? "10px var(--pad-panel)" : 0,
          display: "flex",
          flexDirection: "column",
        })}
      >
        {props.children}
      </div>
    </>
  );
}

export function DockSection(rawProps: DockSectionProps): JSX.Element {
  const props = mergeProps({ collapsed: false, first: false, scroll: false, pad: false }, rawProps);
  const stack = useContext(DockStackContext);
  if (!stack) {
    return (
      <SectionBody
        {...props}
        state={{
          collapsed: () => props.collapsed,
          first: () => props.first,
          get onToggle() {
            return props.onToggle;
          },
        }}
      />
    );
  }
  // Inside a DockStack: the section owns its stack entry (see the header).
  const [weight, setWeight] = createSignal(untrack(() => props.weight ?? 1));
  const [collapsed, setCollapsed] = createSignal(untrack(() => !!props.defaultCollapsed));
  const minBody = () => props.minHeight ?? 66;
  const fixed = () => !!props.fixed;
  const grows = () => !collapsed() && !fixed();
  const entry = {} as DockStackEntry;
  const el = (
    <div
      data-dock-entry
      style={sx({
        flex: grows() ? `${weight()} 1 0px` : "none",
        minHeight: grows() ? `${22 + minBody()}px` : undefined,
        display: "flex",
        flexDirection: "column",
      })}
    >
      <SectionBody
        {...props}
        state={{
          collapsed,
          first: () => stack.indexOf(entry) === 0,
          onToggle: () => setCollapsed((c) => !c),
        }}
      />
    </div>
  ) as HTMLDivElement;
  Object.assign(entry, { el, weight, setWeight, collapsed, fixed, minBody });
  stack.register(entry);
  return el;
}
