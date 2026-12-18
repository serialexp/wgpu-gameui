import * as React from "react";

/** Glass surface for anything floating over the 3D scene. Spread into a style. */
export declare const hudGlass: React.CSSProperties;
/** Same as hudGlass, exposed on the DS namespace. */
export declare const HudGlassStyle: React.CSSProperties;

/** Floating strip of HUD keys pinned to a viewport edge or corner. */
export interface HudBarProps { children?: React.ReactNode; vertical?: boolean; style?: React.CSSProperties }
export declare function HudBar(props: HudBarProps): React.JSX.Element;

export interface HudSepProps { vertical?: boolean }
export declare function HudSep(props: HudSepProps): React.JSX.Element;

/** HUD toggle or action key. `on` latches it. */
export interface HudKeyProps { on?: boolean; onClick?: () => void; title?: string; children?: React.ReactNode; width?: string; mono?: boolean; disabled?: boolean }
export declare function HudKey(props: HudKeyProps): React.JSX.Element;

export interface HudSelectOption { value: string; label?: string; /** Shown on the key instead of label. */ short?: string; shortcut?: string; disabled?: boolean; reason?: string }
/** HUD key showing its current value; opens a radio MenuSheet below (or above with `up`). */
export interface HudSelectProps {
  value?: string;
  options: (string | HudSelectOption)[];
  onChange?: (v: string) => void;
  /** Sheet title and key tooltip. */
  title?: string;
  /** Tiny uppercase prefix on the key, e.g. "Grid". */
  caption?: string;
  /** Open upward — for bars on the bottom edge. */
  up?: boolean;
}
export declare function HudSelect(props: HudSelectProps): React.JSX.Element;
