import * as React from "react";

/** SV plane, hue strip, swatch + hex well. */
export interface ColorPickerProps {
  value?: { h: number;
  s: number;
  v: number };
  onChange?: (v: { h: number;
  s: number;
  v: number }) => void;
}

export declare function ColorPicker(props: ColorPickerProps): React.JSX.Element;
