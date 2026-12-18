// The React-to-Solid traps every port must fix (docs/design/forge-web.md,
// "Porting rules"), found in source text. Comments and strings are not
// parsed out: a port mentions these names only to say it fixed them, and
// then writes the comment so it doesn't match (`class Name`, not the prop).
//
// Also every `var(--token)` a port reads must be defined by the package's
// sheets, or published by a port that sets it in an inline style (ScrollArea's
// `--scroll-gutter`, read by the rows inside it): a misspelt token draws
// nothing, silently, and jsdom can't tell.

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

/**
 * Tokens upstream components read but no upstream sheet defines, always with a fallback
 * (`var(--surface-well, #07090b)`), so they draw the fallback and no theme can reach them.
 * The ports keep them as written; each is accepted only with a fallback, so a misspelling
 * of a real token is still caught. Listed in TODO.md as a DS gap.
 */
export const UPSTREAM_FALLBACK_ONLY: ReadonlySet<string> = new Set([
  "--surface-well", // mobile/Composer
  "--warn-text", // mobile/ListRow
  "--z-modal", // mobile/TouchSheet
  "--dur-fast", // viewport/ViewGizmo
]);

/** The custom properties `css` (one stylesheet's text) defines. */
export function definedTokens(css: string): Set<string> {
  return new Set(Array.from(css.matchAll(/(--[\w-]+)\s*:/g), (match) => match[1]));
}

/** The custom properties a port's `source` publishes: quoted `"--name":` keys of an inline style object. */
export function publishedTokens(source: string): Set<string> {
  return new Set(Array.from(source.matchAll(/["'](--[\w-]+)["']\s*:/g), (match) => match[1]));
}

/** Every token the package's own sheets (styles/ and themes/) define. */
export function packageTokens(packageDir: string): Set<string> {
  const tokens = new Set<string>();
  for (const dir of ["styles", "themes"]) {
    for (const entry of readdirSync(join(packageDir, dir), { withFileTypes: true, recursive: true })) {
      if (!entry.isFile() || !entry.name.endsWith(".css")) continue;
      for (const token of definedTokens(readFileSync(join(entry.parentPath, entry.name), "utf8"))) tokens.add(token);
    }
  }
  return tokens;
}

/**
 * Every trap in one file's `source`; with `tokens`, also every `var(--name)`
 * that names none of them. A name built in a template literal
 * (`var(--accent-key${k}-top)`) must at least prefix one.
 */
export function lintSource(file: string, source: string, tokens?: ReadonlySet<string>): Finding[] {
  const findings: Finding[] = [];
  if (tokens) {
    for (const match of source.matchAll(/var\((--[\w-]+)(\$\{)?(\s*,)?/g)) {
      const [, name, template, fallback] = match;
      const known = template
        ? Array.from(tokens).some((token) => token.startsWith(name))
        : tokens.has(name) || (!!fallback && UPSTREAM_FALLBACK_ONLY.has(name));
      if (!known) {
        findings.push({
          file,
          line: lineOf(source, match.index),
          rule: "token",
          message: `${name}${template ? "…" : ""} is defined by no sheet and published by no port`,
        });
      }
    }
  }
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

/**
 * Every trap under `dir` (tests and generated files excluded), with paths relative to it.
 * With `tokens`, the tokens any of those ports publishes count as defined too.
 */
export function lintTree(dir: string, tokens?: ReadonlySet<string>): Finding[] {
  const files = sources(dir)
    .filter((path) => !relative(dir, path).startsWith("generated"))
    .map((path) => ({ path, source: readFileSync(path, "utf8") }));
  let known = tokens;
  if (tokens) {
    const all = new Set(tokens);
    for (const { source } of files) for (const token of publishedTokens(source)) all.add(token);
    known = all;
  }
  return files.flatMap(({ path, source }) => lintSource(relative(dir, path), source, known));
}

export function formatFinding(finding: Finding): string {
  return `${finding.file}:${finding.line}: ${finding.rule}: ${finding.message}`;
}
