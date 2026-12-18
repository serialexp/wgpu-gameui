import * as React from "react";

/** 28×15 pill switch for inline booleans in popovers. */
export interface SwitchProps {
  on?: boolean;
  onChange?: (on: boolean) => void;
}

export declare function Switch(props: SwitchProps): React.JSX.Element;
