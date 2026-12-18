// Port of components/sidebar/DockStack.jsx (Forge DS snapshot 1797569150-6948).
//
// Vertical stack of DockSections filling a dock. Expanded sections share the height by weight;
// a horizontal Splitter sits between adjacent expanded sections. Collapsed sections shrink to
// their header, and the rest take the space. `fixed` sections size to content.
//
// Deviation: the sections register themselves through DockStackContext instead of being cloned
// (see DockSection.tsx). The stack resolves its children inside the provider, keeps the ones that
// registered, in order, and puts a Splitter between each pair that both grow.

import {
  children,
  createComputed,
  createMemo,
  createSignal,
  For,
  type JSX,
  Show,
} from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { Splitter } from "../layout/Splitter.tsx";
import { type DockStackApi, DockStackContext, type DockStackEntry, dockGrows } from "./DockSection.tsx";

/** Fills a dock with stacked DockSections — weighted heights, splitters between expanded sections, collapse to header. */
export interface DockStackProps {
  /** DockSection elements. Their weight / fixed / minHeight / defaultCollapsed props are read here. */
  children: JSX.Element;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
}

export function DockStack(props: DockStackProps): JSX.Element {
  const byEl = new Map<Element, DockStackEntry>();
  const [order, setOrder] = createSignal<DockStackEntry[]>([]);
  const api: DockStackApi = {
    register: (entry) => {
      byEl.set(entry.el, entry);
    },
    indexOf: (entry) => order().indexOf(entry),
  };

  // Height drag between entry i-1 and entry i, exactly as upstream.
  const drag = (i: number) => (e: MouseEvent) => {
    const list = order();
    const a = list[i - 1];
    const b = list[i];
    if (!a || !b) return;
    const ra = a.el.getBoundingClientRect();
    const rb = b.el.getBoundingClientRect();
    const minA = 22 + a.minBody();
    const minB = 22 + b.minBody();
    const total = ra.height + rb.height;
    const na = Math.min(total - minB, Math.max(minA, e.clientY - ra.top - 3));
    list.forEach((x, k) => {
      if (k === i - 1) x.setWeight(na);
      else if (k === i) x.setWeight(total - na);
      else if (dockGrows(x)) x.setWeight(x.el.getBoundingClientRect().height);
    });
  };

  function Resolve(): JSX.Element {
    const resolved = children(() => props.children);
    const nodes = createMemo(() => resolved.toArray().filter((n): n is Element => n instanceof Element && byEl.has(n)));
    createComputed(() => setOrder(nodes().map((n) => byEl.get(n) as DockStackEntry)));
    return (
      <For each={order()}>
        {(entry, i) => (
          <>
            <Show when={i() > 0 && dockGrows(order()[i() - 1]) && dockGrows(entry)}>
              <Splitter orientation="horizontal" onDrag={(e) => drag(i())(e)} />
            </Show>
            {entry.el}
          </>
        )}
      </For>
    );
  }

  return (
    <div style={sx({ display: "flex", flexDirection: "column", height: "100%", minHeight: 0, ...props.style })}>
      <DockStackContext.Provider value={api}>
        <Resolve />
      </DockStackContext.Provider>
    </div>
  );
}
