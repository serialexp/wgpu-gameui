import * as React from "react";

/** The press primitive — a face plate on a plinth; everything you press in Forge is a Key. */
export interface KeyProps {
  tone?: "default" | "accent" | "danger" | "ghost" | "sunken" | "latch";
  held?: boolean;
  disabled?: boolean;
  hollow?: boolean;
  travel?: number;
  radius?: number;
  size?: number;
  width?: string;
  pad?: string;
  fontSize?: number;
  mono?: boolean;
  block?: boolean;
  flex?: boolean;
  color?: string;
  title?: string;
  onClick?: () => void;
  children?: React.ReactNode;
  style?: React.CSSProperties;
  faceStyle?: React.CSSProperties;
  /** Tab-reachable. Defaults to true when `onClick` is set and not disabled. Enter clicks; Space presses on keydown, clicks on keyup. */
  focusable?: boolean;
  /** Force the focus ring — for composites that own focus themselves (Checkbox) and specimens. */
  ring?: boolean;
}

export declare function Key(props: KeyProps): React.JSX.Element;
