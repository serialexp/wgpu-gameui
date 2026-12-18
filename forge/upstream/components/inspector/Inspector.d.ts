import * as React from "react";

/**
 * The named property-panel assembly: identity, grouped properties, one commit footer.
 * @startingPoint section="Assemblies" subtitle="Property panel, three selection states" viewport="320x560"
 */
export interface InspectorProps {
  tab?: string;
  selection?: "single" | "multi" | "none";
  name?: string;
  path?: string;
  count?: number;
  dirty?: boolean;
  onApply?: () => void;
  onRevert?: () => void;
  onDelete?: () => void;
  onClose?: () => void;
  children?: React.ReactNode;
  maxBodyHeight?: number;
}

export declare function Inspector(props: InspectorProps): React.JSX.Element;
