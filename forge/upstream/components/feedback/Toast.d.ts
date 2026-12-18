import * as React from "react";

/** Transient floating notice with tone pip. */
export interface ToastProps {
  title: React.ReactNode;
  body?: React.ReactNode;
  tone?: "info" | "ok" | "warn" | "error";
  onClose?: () => void;
}

export declare function Toast(props: ToastProps): React.JSX.Element;
