import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { buildManifest, indexDeclarations, serializeManifest, sourceExports } from "./manifest-lib.ts";
import { MANIFEST_PATH, UPSTREAM_DIR } from "./paths.ts";

describe("forge/manifest.json", () => {
  it("is what `pnpm manifest` generates from the snapshot", () => {
    expect(readFileSync(MANIFEST_PATH, "utf8")).toBe(serializeManifest(buildManifest(UPSTREAM_DIR)));
  });
});

describe("sourceExports", () => {
  it("reads every export form, and tells functions from values", () => {
    const text = `
      import React from "react";
      export function Key() { return <div/>; }
      export const Arrow = (p) => <span/>;
      export const Wrapped = React.forwardRef((p, ref) => <span ref={ref}/>);
      export const Memo = memo(function M() { return null; });
      export const Config = { a: 1 };
      export const GUT = 52;
      function Local() { return null; }
      const Value = 3;
      export { Local, Value as Renamed };
      export default Local;
    `;
    expect(sourceExports("x/Key.jsx", text)).toEqual([
      { name: "Key", isFunction: true },
      { name: "Arrow", isFunction: true },
      { name: "Wrapped", isFunction: true },
      { name: "Memo", isFunction: true },
      { name: "Config", isFunction: false },
      { name: "GUT", isFunction: false },
      { name: "Local", isFunction: true },
      { name: "Renamed", isFunction: false },
      { name: "Local", isFunction: true },
    ]);
  });

  it("refuses an export it cannot resolve", () => {
    expect(() => sourceExports("x/A.jsx", "export { Missing };")).toThrow(/does not declare/);
  });
});

describe("indexDeclarations", () => {
  it("pairs each PascalCase declaration with the source its comment names", () => {
    const text = [
      "/** From components/keys/Key.jsx. */",
      "export interface KeyProps {}",
      "export declare function Key(props: KeyProps): React.JSX.Element;",
      "/** From components/keys/SplitButton.jsx. Split key: the main half runs the action. */",
      "export declare function SplitButton(props: any): React.JSX.Element;",
      "/** From components/code/CodeView.jsx. */",
      "export declare const GUT: number;",
      "export declare const ForgeThing: any;",
    ].join("\n");
    expect(indexDeclarations(text)).toEqual([
      { name: "Key", source: "components/keys/Key.jsx" },
      { name: "SplitButton", source: "components/keys/SplitButton.jsx" },
      { name: "ForgeThing", source: "components/code/CodeView.jsx" },
    ]);
  });
});
