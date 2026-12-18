import * as React from "react";

/** Persistent inline message with leading tone rule. */
export interface BannerProps {
  tone?: "info" | "warn" | "error";
  children?: React.ReactNode;
}

export declare function Banner(props: BannerProps): React.JSX.Element;
