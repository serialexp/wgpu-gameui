// Port of components/keys/IconKey.jsx (Forge DS snapshot 1797569150-6948).
//
// Square glyph key. size 24 toolbar · 17 dock header / inline · 18 status toggle.

import type { JSX } from "solid-js";
import { renderGlyph } from "./Icon.tsx";
import { Key, type KeyTone } from "./Key.tsx";

/** Square glyph-only key: 24 toolbar, 18 status toggle, 17 header/inline. */
export interface IconKeyProps {
  glyph: JSX.Element;
  size?: 24 | 18 | 17 | number;
  tone?: KeyTone;
  held?: boolean;
  hollow?: boolean;
  disabled?: boolean;
  travel?: number;
  title?: string;
  onClick?: () => void;
}

export function IconKey(props: IconKeyProps): JSX.Element {
  const size = () => props.size ?? 24;
  const fontSize = () => (size() >= 24 ? 12 : size() >= 18 ? 11 : 10);
  return (
    <Key
      tone={props.tone ?? "default"}
      held={props.held}
      hollow={props.hollow}
      disabled={props.disabled}
      travel={props.travel}
      size={size()}
      fontSize={fontSize()}
      title={props.title}
      onClick={props.onClick}
    >
      {renderGlyph(props.glyph)}
    </Key>
  );
}
