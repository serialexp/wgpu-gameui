// Port of components/graph/GraphNode.jsx (Forge DS snapshot 1797569150-6948).
//
// A graph node: category-tinted 22px header (▾ collapses to the header; ports then merge to one
// stub per side), output rows, optional preview well, input rows. An unconnected input with a
// `field` edits its value inline; once wired, the field gives way to the bare label (the wire
// owns the value). Positioned absolutely at node.x / node.y in world space. Geometry comes from
// layoutNode(), so the host can place wires without measuring the DOM.
// Selected: accent edge; primary (last-picked): brighter edge + glow. lifted: deeper drop while moving.
//
// Rows and ports render through <Index>, so a node whose data changes (a field edit, a move inside
// NodeCanvas) updates its rows in place rather than remounting them: a NumberField mid-drag keeps
// its drag when its own onChange rewrites the node.

import { type Accessor, createMemo, createSignal, Index, type JSX, Match, mergeProps, Show, Switch } from "solid-js";
import { stopAtSurface } from "../foundation/surface.ts";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { Checkbox } from "../forms/Checkbox.tsx";
import { Dropdown } from "../forms/Dropdown.tsx";
import { NumberField } from "../forms/NumberField.tsx";
import { Slider } from "../forms/Slider.tsx";
import { GraphPort, type GraphPortState, type GraphPortType } from "./GraphPort.tsx";
import { HEADER, type NodeLayout, type NodeRow, layoutNode, portColor, REROUTE } from "./graphGeometry.ts";

export interface GraphPortData {
  id: string;
  label?: string;
  type: GraphPortType;
  /** Inline editor shown while the input is unwired (inputs only). Slider is 0–1. */
  field?: "number" | "slider" | "dropdown" | "checkbox" | "color";
  value?: unknown;
  options?: string[];
  step?: number;
  precision?: number;
  min?: number;
  max?: number;
  /** Standalone use only — NodeCanvas derives this from edges. */
  connected?: boolean;
}

export type GraphNodeCategory = "input" | "texture" | "color" | "math" | "vector" | "shader" | "output" | "event" | "flow";

export interface GraphNodeData {
  id: string;
  /** "reroute" = pass-through dot: needs only id/x/y; its type is inherited from what feeds it. */
  kind?: "node" | "reroute";
  title?: string;
  /** Header tint: --node-<category>. */
  category?: GraphNodeCategory;
  x: number;
  y: number;
  /** Default 176. */
  width?: number;
  collapsed?: boolean;
  /** Right-aligned mono header readout. */
  meta?: string;
  inputs?: GraphPortData[];
  outputs?: GraphPortData[];
  /** Fills a sunken well between outputs and inputs. */
  preview?: JSX.Element;
  /** Default 96. */
  previewHeight?: number;
}

export type GraphPortStateFn = (side: "in" | "out", portId: string, type: GraphPortType) => GraphPortState;

/** Graph node: category-tinted header that collapses, output rows, optional preview, input rows with inline fields. */
export interface GraphNodeProps {
  node: GraphNodeData;
  /** From layoutNode(); computed if omitted. */
  layout?: NodeLayout;
  /** Set of "in:<node>:<port>" / "out:<node>:<port>" keys (connectedPorts(edges)). */
  connected?: Set<string>;
  selected?: boolean;
  /** Last-picked node of the selection: brighter edge, glow, raised. */
  primary?: boolean;
  /** Being moved — deeper drop shadow. */
  lifted?: boolean;
  portState?: GraphPortStateFn;
  onMouseDown?: (e: MouseEvent) => void;
  onPortMouseDown?: (portId: string, side: "in" | "out", e: MouseEvent) => void;
  onToggleCollapse?: (collapsed: boolean) => void;
  onFieldChange?: (portId: string, value: unknown) => void;
  style?: SxStyle;
}

const labelStyle: SxStyle = {
  flex: 1,
  minWidth: 0,
  overflow: "hidden",
  textOverflow: "ellipsis",
  whiteSpace: "nowrap",
  fontSize: "var(--text-row)",
  color: "var(--ink-row)",
  textShadow: "var(--carve)",
};
const boxStyle: SxStyle = { flex: "none", width: "56%" };

function Field(props: { port: GraphPortData; onChange: (v: unknown) => void }): JSX.Element {
  const lab = () => <span style={sx(labelStyle)}>{props.port.label}</span>;
  const sliderValue = () => (props.port.value != null ? (props.port.value as number) : 0.5);
  return (
    <Switch fallback={lab()}>
      <Match when={props.port.field === "number"}>
        {lab()}
        <span data-field="" style={sx(boxStyle)}>
          <NumberField
            value={props.port.value != null ? (props.port.value as number) : 0}
            step={props.port.step != null ? props.port.step : 0.1}
            precision={props.port.precision != null ? props.port.precision : 2}
            min={props.port.min}
            max={props.port.max}
            onChange={(v) => props.onChange(v)}
          />
        </span>
      </Match>
      <Match when={props.port.field === "dropdown"}>
        {lab()}
        <span data-field="" style={sx(boxStyle)}>
          <Dropdown options={props.port.options || []} value={props.port.value as string | undefined} onChange={(v) => props.onChange(v)} />
        </span>
      </Match>
      <Match when={props.port.field === "checkbox"}>
        <span data-field="">
          <Checkbox checked={!!props.port.value} label={props.port.label} onChange={(v) => props.onChange(v)} />
        </span>
      </Match>
      <Match when={props.port.field === "color"}>
        {lab()}
        <span
          data-field=""
          title={props.port.value as string | undefined}
          style={sx({
            flex: "none",
            width: "56%",
            height: "14px",
            boxSizing: "border-box",
            borderRadius: "var(--radius)",
            border: "1px solid var(--well-border)",
            boxShadow: "inset 0 0 0 1px rgba(255,255,255,0.08)",
            background: (props.port.value as string | undefined) || "#808080",
          })}
        />
      </Match>
      <Match when={props.port.field === "slider"}>
        <span data-field="" style={sx({ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: "2px" })}>
          <span style={sx({ display: "flex", alignItems: "center", height: "18px" })}>
            {lab()}
            <span style={sx({ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-2)" })}>
              {sliderValue().toFixed(2)}
            </span>
          </span>
          <Slider value={sliderValue()} onChange={(v) => props.onChange(v)} />
        </span>
      </Match>
    </Switch>
  );
}

// Reroute: a type-coloured dot sitting on its wire. Drag the dot to move it; its in/out nubs appear on hover
// (and while a wire is dragged over it) — drag a nub to wire, drop a wire on a nub to connect.
function Reroute(props: GraphNodeProps): JSX.Element {
  const [h, setH] = createSignal(false);
  const W = REROUTE.w;
  const H = REROUTE.h;
  const t = (): GraphPortType => (props.node.outputs || [])[0]?.type || "any";
  const c = () => portColor(t());
  const inC = () => !!props.connected?.has(`in:${props.node.id}:in`);
  const outC = () => !!props.connected?.has(`out:${props.node.id}:out`);
  const ps = (side: "in" | "out"): GraphPortState => (props.portState ? props.portState(side, side, t()) : "idle");
  const nub = (side: "in" | "out") => {
    const s = () => ps(side);
    const show = () => h() || props.selected || s() === "target" || s() === "refused" || s() === "hover";
    const down = (e: MouseEvent) => props.onPortMouseDown?.(side, side, e);
    return (
      <GraphPort
        type={t()}
        connected={side === "in" ? inC() : outC()}
        state={s()}
        nodeId={props.node.id}
        portId={side}
        side={side}
        title={`${side} · ${t()}`}
        onMouseDown={props.onPortMouseDown ? down : undefined}
        style={{
          position: "absolute",
          left: `${(side === "in" ? 0 : W) - 4.5}px`,
          top: `${H / 2 - 4.5}px`,
          width: "9px",
          height: "9px",
          opacity: show() ? (s() === "dim" ? 0.3 : 1) : 0,
        }}
      />
    );
  };
  return (
    <div
      data-node-id={props.node.id}
      onMouseDown={(e) => props.onMouseDown?.(e)}
      onMouseEnter={() => setH(true)}
      onMouseLeave={() => setH(false)}
      title={`Reroute · ${t()}`}
      style={sx({
        position: "absolute",
        left: `${props.node.x}px`,
        top: `${props.node.y}px`,
        width: `${W}px`,
        height: `${H}px`,
        zIndex: props.selected ? 3 : 1,
        cursor: "move",
      })}
    >
      <Show when={inC() || outC()}>
        <span
          style={sx({
            position: "absolute",
            left: inC() ? 0 : `${W / 2}px`,
            right: outC() ? 0 : `${W / 2}px`,
            top: `${H / 2 - 1}px`,
            height: "2px",
            background: c(),
            opacity: 0.82,
          })}
        />
      </Show>
      <span
        style={sx({
          position: "absolute",
          left: `${(W - 12) / 2}px`,
          top: `${(H - 12) / 2}px`,
          width: "12px",
          height: "12px",
          boxSizing: "border-box",
          borderRadius: "50%",
          background: c(),
          border: "1px solid rgba(0,0,0,0.7)",
          boxShadow: props.selected
            ? `0 0 0 2px ${props.primary ? "var(--accent-tick)" : "var(--accent)"}, 0 0 0 4px var(--accent-ring)`
            : h()
              ? `0 0 0 3px color-mix(in oklab, ${c()} 30%, transparent)`
              : "0 1px 3px rgba(0,0,0,0.6)",
        })}
      />
      {nub("in")}
      {nub("out")}
    </div>
  );
}

function FullNode(props: GraphNodeProps & { L: Accessor<NodeLayout> }): JSX.Element {
  const cat = () => props.node.category || "flow";
  const collapsed = () => !!props.node.collapsed;
  const isConn = (side: "in" | "out", p: GraphPortData) => !!props.connected?.has(`${side}:${props.node.id}:${p.id}`) || !!p.connected;
  const ps = (side: "in" | "out", p: GraphPortData): GraphPortState =>
    props.portState ? props.portState(side, p.id, p.type) : "idle";
  const [hk, setHk] = createSignal(false);
  const toggle = () => props.onToggleCollapse?.(!collapsed());
  const edge = () => (props.selected ? (props.primary ? "var(--accent-tick)" : "var(--accent)") : "var(--edge-sheet)");
  const stub = (side: "in" | "out", list: () => GraphPortData[]) => {
    const pick = createMemo(() => {
      const l = list();
      if (!l.length) return null;
      return l.find((p) => isConn(side, p)) || l[0];
    });
    return (
      <Show when={pick()}>
        {(c) => {
          const pt = () => props.L().ports[`${side}:${c().id}`];
          return (
            <GraphPort
              type={c().type}
              connected={list().some((p) => isConn(side, p))}
              side={side}
              style={{ position: "absolute", left: `${pt().x - 7.5}px`, top: `${pt().y - 7.5}px` }}
            />
          );
        }}
      </Show>
    );
  };
  const rowKey = (r: NodeRow) => r.side + r.port.id;
  return (
    <div
      data-node-id={props.node.id}
      onMouseDown={(e) => props.onMouseDown?.(e)}
      style={sx(
        {
          position: "absolute",
          left: `${props.node.x}px`,
          top: `${props.node.y}px`,
          width: `${props.L().w}px`,
          height: `${props.L().h}px`,
          boxSizing: "border-box",
          borderRadius: "var(--radius-panel)",
          background: "var(--surface-dock-opaque)",
          zIndex: props.primary ? 3 : props.selected ? 2 : 1,
          fontFamily: "var(--font-sans)",
          userSelect: "none",
          boxShadow: props.lifted
            ? "0 18px 40px rgba(0,0,0,0.7), 0 3px 8px rgba(0,0,0,0.55)"
            : "0 6px 18px rgba(0,0,0,0.55), 0 1px 3px rgba(0,0,0,0.5)",
        },
        props.style,
      )}
    >
      <div
        onDblClick={toggle}
        style={sx({
          position: "absolute",
          left: 0,
          right: 0,
          top: 0,
          height: `${HEADER}px`,
          display: "flex",
          alignItems: "center",
          gap: "3px",
          padding: "0 8px 0 3px",
          boxSizing: "border-box",
          borderRadius: collapsed() ? "var(--radius-panel)" : "var(--radius-panel) var(--radius-panel) 0 0",
          background: `linear-gradient(180deg, rgba(255,255,255,0.1), rgba(0,0,0,0.16)), var(--node-${cat()})`,
          boxShadow: `inset 0 1px 0 rgba(255,255,255,0.12)${collapsed() ? "" : ", inset 0 -1px 0 #0a0b0d"}`,
        })}
      >
        <span
          onMouseDown={stopAtSurface}
          onClick={toggle}
          onMouseEnter={() => setHk(true)}
          onMouseLeave={() => setHk(false)}
          title={collapsed() ? "Expand" : "Collapse"}
          style={sx({
            flex: "none",
            width: "var(--key-header)",
            height: "var(--key-header)",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            borderRadius: "var(--radius)",
            fontSize: "10px",
            cursor: "pointer",
            background: hk() ? "rgba(255,255,255,0.1)" : "transparent",
            color: hk() ? "var(--ink-value)" : "var(--ink-body-2)",
          })}
        >
          {collapsed() ? "▸" : "▾"}
        </span>
        <span
          title={props.node.title}
          style={sx({
            flex: 1,
            minWidth: 0,
            fontSize: "var(--text-row)",
            fontWeight: 500,
            color: "var(--ink-title)",
            textShadow: "var(--carve-deep)",
            whiteSpace: "nowrap",
            overflow: "hidden",
            textOverflow: "ellipsis",
          })}
        >
          {props.node.title}
        </span>
        <Show when={props.node.meta}>
          <span style={sx({ flex: "none", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-body-2)" })}>
            {props.node.meta}
          </span>
        </Show>
      </div>
      <Index each={props.L().rows}>
        {(r) => {
          const slider = () => r().field && r().port.field === "slider";
          const change = (v: unknown) => props.onFieldChange?.(r().port.id, v);
          return (
            <div
              data-row={rowKey(r())}
              style={sx({
                position: "absolute",
                left: 0,
                right: 0,
                top: `${r().y}px`,
                height: `${r().h}px`,
                display: "flex",
                gap: "6px",
                boxSizing: "border-box",
                alignItems: slider() ? "flex-start" : "center",
                justifyContent: r().side === "out" ? "flex-end" : "flex-start",
                padding: r().side === "out" ? "0 12px 0 8px" : `${slider() ? "2px" : "0"} 8px 0 12px`,
              })}
            >
              <Show when={r().field} fallback={<span style={sx(labelStyle, { flex: "none", maxWidth: "100%" })}>{r().port.label}</span>}>
                <Field port={r().port} onChange={change} />
              </Show>
            </div>
          );
        }}
      </Index>
      <Show when={props.L().previewY != null}>
        <div
          style={sx({
            position: "absolute",
            left: "8px",
            right: "8px",
            top: `${props.L().previewY}px`,
            height: `${props.node.previewHeight || 96}px`,
            boxSizing: "border-box",
            overflow: "hidden",
            borderRadius: "var(--radius)",
            border: "1px solid var(--well-border)",
            boxShadow: "var(--well-inset)",
            background: "#000",
          })}
        >
          {props.node.preview}
        </div>
      </Show>
      <Show
        when={collapsed()}
        fallback={
          <Index each={props.L().rows}>
            {(r) => {
              const pt = () => props.L().ports[`${r().side}:${r().port.id}`];
              const down = (e: MouseEvent) => props.onPortMouseDown?.(r().port.id, r().side, e);
              return (
                <GraphPort
                  type={r().port.type}
                  connected={isConn(r().side, r().port)}
                  state={ps(r().side, r().port)}
                  nodeId={props.node.id}
                  portId={r().port.id}
                  side={r().side}
                  title={r().port.label ? `${r().port.label} · ${r().port.type}` : r().port.type}
                  onMouseDown={props.onPortMouseDown ? down : undefined}
                  style={{ position: "absolute", left: `${pt().x - 7.5}px`, top: `${pt().y - 7.5}px` }}
                />
              );
            }}
          </Index>
        }
      >
        {stub("in", () => props.node.inputs || [])}
        {stub("out", () => props.node.outputs || [])}
      </Show>
      <div
        style={sx({
          position: "absolute",
          inset: 0,
          borderRadius: "var(--radius-panel)",
          border: `1px solid ${edge()}`,
          pointerEvents: "none",
          boxShadow: props.selected
            ? `0 0 0 1px ${props.primary ? "var(--accent-glow)" : "var(--accent-ring)"}`
            : "inset 0 1px 0 rgba(255,255,255,0.04)",
        })}
      />
    </div>
  );
}

export function GraphNode(rawProps: GraphNodeProps): JSX.Element {
  const props = mergeProps({ selected: false, primary: false, lifted: false }, rawProps);
  const L = createMemo(() => props.layout || layoutNode(props.node, props.connected));
  return (
    <Show when={props.node.kind === "reroute"} fallback={<FullNode {...props} L={L} />}>
      <Reroute {...props} />
    </Show>
  );
}
