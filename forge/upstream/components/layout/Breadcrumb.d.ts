import * as React from "react";

/** Path crumbs in a shallow well; last segment emphasised. */
export interface BreadcrumbProps {
  items: string[];
  onSelect?: (item: string, index: number) => void;
}

export declare function Breadcrumb(props: BreadcrumbProps): React.JSX.Element;
