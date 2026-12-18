// Port of components/forms/TagInput.jsx (Forge DS snapshot 1797569150-6948).

import { createSignal, Index, type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { FIELD_H } from "./wellStyle.ts";

/** Well holding pill tags; Enter adds, Backspace removes. */
export interface TagInputProps {
  tags: string[];
  onChange?: (tags: string[]) => void;
  placeholder?: string;
}

export function TagInput(rawProps: TagInputProps): JSX.Element {
  const props = mergeProps({ tags: [] as string[], placeholder: "Add tag…" }, rawProps);
  const [draft, setDraft] = createSignal("");
  const [focus, setFocus] = createSignal(false);
  const key = (e: KeyboardEvent) => {
    const d = draft();
    if (e.key === "Enter" && d.trim()) {
      props.onChange?.(props.tags.concat([d.trim()]));
      setDraft("");
    } else if (e.key === "Backspace" && !d && props.tags.length) {
      props.onChange?.(props.tags.slice(0, -1));
    }
  };
  return (
    <div
      style={sx({
        display: "flex",
        flexWrap: "wrap",
        alignItems: "center",
        gap: "4px",
        minHeight: FIELD_H,
        boxSizing: "border-box",
        padding: "2px 5px",
        borderRadius: "var(--radius)",
        background: focus() ? "var(--well-focus)" : "var(--well)",
        border: `1px solid ${focus() ? "var(--accent)" : "var(--well-border)"}`,
        boxShadow: focus() ? "var(--well-focus-ring)" : "var(--well-inset)",
      })}
    >
      <Index each={props.tags}>
        {(t, i) => (
          <span
            style={sx({
              display: "inline-flex",
              alignItems: "center",
              gap: "4px",
              padding: "1px 4px 1px 7px",
              borderRadius: "var(--radius-pill)",
              fontSize: "10.5px",
              color: "var(--ink-menu)",
              background: "linear-gradient(180deg, rgba(255,255,255,0.15), rgba(255,255,255,0.06))",
              border: "1px solid rgba(0,0,0,0.55)",
              boxShadow: "var(--key-inset)",
            })}
          >
            {t()}
            <span
              onClick={() => props.onChange?.(props.tags.filter((_, k) => k !== i))}
              style={sx({
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                width: "13px",
                height: "13px",
                borderRadius: "7px",
                fontSize: "11px",
                color: "var(--ink-glyph)",
                cursor: "pointer",
              })}
            >
              ×
            </span>
          </span>
        )}
      </Index>
      <input
        value={draft()}
        placeholder={props.placeholder}
        onInput={(e) => setDraft(e.currentTarget.value)}
        onKeyDown={key}
        onFocus={() => setFocus(true)}
        onBlur={() => setFocus(false)}
        style={sx({
          flex: 1,
          minWidth: "60px",
          background: "transparent",
          border: "none",
          outline: "none",
          fontFamily: "var(--font-sans)",
          fontSize: "var(--text-body)",
          color: "var(--ink-value)",
          padding: "0 2px",
        })}
      />
    </div>
  );
}
