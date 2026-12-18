import * as React from "react";

export interface ProgressStep {
  id: string;
  label: string;
  state: "pending" | "running" | "done" | "warn" | "error" | "skipped";
  /** Running step: items done / total — feeds the bar and the "34 / 128" readout. */
  count?: number;
  total?: number;
  /** Finished step: how long it took. */
  ms?: number;
  /** Shown under warn / error steps (selectable mono). */
  detail?: string;
}

/** Modal for long tasks (build, bake, import): overall bar, step list, elapsed / ETA, collapsible log, cancel or background. */
export interface ProgressDialogProps {
  open?: boolean;
  title: React.ReactNode;
  state?: "running" | "cancelling" | "done" | "error" | "cancelled";
  steps?: ProgressStep[];
  /** 0–1 overall. Omit to derive from steps; null = indeterminate. */
  progress?: number | null;
  /** Status line while running. Defaults to the running step + count. */
  status?: string;
  /** Elapsed clock starts here (ms or Date). */
  startedAt?: number | Date;
  /** Seconds left, if the app can estimate it. */
  eta?: number;
  /** Raw output lines; the Log disclosure follows the tail. */
  log?: string[];
  defaultLogOpen?: boolean;
  /** Status line when done. */
  summary?: string;
  /** Running: Cancel key. Switch state to "cancelling" until the task stops. */
  onCancel?: () => void;
  /** Running: "Run in Background" key and Esc. Omit and Esc does nothing while running. */
  onBackground?: () => void;
  onClose?: () => void;
  /** error / cancelled: primary key becomes Retry. */
  onRetry?: () => void;
  /** Finished: ghost "Open Log" key (e.g. jump to Console). */
  onShowLog?: () => void;
  closeLabel?: string;
  /** "list" (default): step list with marks and durations. "bars": two bars — overall "Step i / n", then the current step with its own count — no list; warn/error details still show. No steps at all = one bar + status. */
  layout?: "list" | "bars";
  /** px cap for the steps + log region, which scrolls past it — title, bar and keys always stay visible. Default 220. */
  maxBody?: number;
  width?: number;
  inline?: boolean;
  autoFocus?: boolean;
}

export declare function ProgressDialog(props: ProgressDialogProps): React.JSX.Element | null;
