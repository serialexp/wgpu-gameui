import * as React from "react";

/** Asset/file value well with browse and clear keys plus a meta line. */
export interface FileFieldProps {
  label?: string;
  file?: { name: string;
  meta: string } | null;
  mixed?: boolean;
  mixedCount?: number;
  accept?: string;
  onBrowse?: () => void;
  onClear?: () => void;
  labelWidth?: number;
}

export declare function FileField(props: FileFieldProps): React.JSX.Element;
