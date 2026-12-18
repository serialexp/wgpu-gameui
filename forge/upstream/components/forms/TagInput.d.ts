import * as React from "react";

/** Well holding pill tags; Enter adds, Backspace removes. */
export interface TagInputProps {
  tags: string[];
  onChange?: (tags: string[]) => void;
  placeholder?: string;
}

export declare function TagInput(props: TagInputProps): React.JSX.Element;
