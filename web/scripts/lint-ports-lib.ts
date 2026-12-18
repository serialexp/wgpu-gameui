// The React-to-Solid traps every port must fix (docs/design/forge-web.md,
// "Porting rules"), found in source text. Comments and strings are not
// parsed out: a port mentions these names only to say it fixed them, and
// then writes the comment so it doesn't match (`class Name`, not the prop).

import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

export interface Finding {
  file: string;
  line: number;
  rule: string;
  message: string;
}

/** Attributes React spells differently, on any element or component. */
const RENAMED: [RegExp, string, string][] = [
  [/\bclassName\s*=/g, "className", "Solid uses `class`"],
  [/\bhtmlFor\s*=/g, "htmlFor", "Solid uses `for`"],
  [/\bonDoubleClick\s*=/g, "onDoubleClick", "Solid uses `onDblClick`"],
];

/** Native fields whose React `onChange` fires per keystroke; the DOM's on commit. */
const FIELDS = new Set(["input", "textarea", "select"]);

function lineOf(source: string, index: number): number {
  let line = 1;
  for (let i = 0; i < index; i++) if (source.charCodeAt(i) === 10) line++;
  return line;
}

/** The end of the JSX opening tag starting at `start` (`<`): its `>` outside braces and quotes. */
function tagEnd(source: string, start: number): number {
  let depth = 0;
  let quote = "";
  for (let i = start + 1; i < source.length; i++) {
    const c = source[i];
    if (quote) {
      if (c === "\\") i++;
      else if (c === quote) quote = "";
    } else if (c === '"' || c === "'" || c === "`") quote = c;
    else if (c === "{") depth++;
    else if (c === "}") depth--;
    else if (c === ">" && depth === 0) return i;
  }
  return source.length;
}

/** Every trap in one file's `source`. */
export function lintSource(file: string, source: string): Finding[] {
  const findings: Finding[] = [];
  for (const [pattern, rule, message] of RENAMED) {
    for (const match of source.matchAll(pattern)) {
      findings.push({ file, line: lineOf(source, match.index), rule, message });
    }
  }
  for (const match of source.matchAll(/<([a-z][a-z0-9]*)\b/g)) {
    if (!FIELDS.has(match[1])) continue;
    const tag = source.slice(match.index, tagEnd(source, match.index));
    const change = /\bonChange\s*=/.exec(tag);
    if (change) {
      findings.push({
        file,
        line: lineOf(source, match.index + change.index),
        rule: "onChange",
        message: `<${match[1]} onChange> fires on commit in the DOM; React's fires per keystroke: use onInput`,
      });
    }
  }
  return findings.sort((a, b) => a.line - b.line);
}

function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true, recursive: true })
    .filter((entry) => entry.isFile() && /\.tsx?$/.test(entry.name) && !/\.test\.tsx?$/.test(entry.name))
    .map((entry) => join(entry.parentPath, entry.name))
    .sort();
}

/** Every trap under `dir` (tests excluded), with paths relative to it. */
export function lintTree(dir: string): Finding[] {
  return sources(dir).flatMap((path) => lintSource(relative(dir, path), readFileSync(path, "utf8")));
}

export function formatFinding(finding: Finding): string {
  return `${finding.file}:${finding.line}: ${finding.rule}: ${finding.message}`;
}
