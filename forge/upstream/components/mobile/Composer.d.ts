import * as React from "react";

/** Touch message composer (a.k.a. chat input, prompt bar) docked to the bottom edge. Auto-growing well (≤ 6 lines) + 44pt Send / Stop keys + status line with run / offline state and a tappable context meter. */
export interface ComposerProps {
  value?: string;
  onChange?: (v: string) => void;
  /** Send key or ⌘/Ctrl+Enter. */
  onSend?: (v: string) => void;
  /** Shown as the danger key while `running`. */
  onStop?: () => void;
  running?: boolean;
  /** No connection to the server: Send disabled, "Offline — reconnecting" on the status line. Connected shows nothing. */
  offline?: boolean;
  /** Token use. Meter turns warn at 80%. */
  context?: { used: number; max: number };
  /** Tap on the meter — open the session sheet at Context (Compact / Clear). */
  onContext?: () => void;
  placeholder?: string;
  /** Home-indicator inset in pt. */
  safeBottom?: number;
  disabled?: boolean;
}

export declare function Composer(props: ComposerProps): React.JSX.Element;
