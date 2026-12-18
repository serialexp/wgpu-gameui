// Flag the React-to-Solid traps, and tokens no sheet defines, in the package's ports.
//   pnpm lint:ports
import { formatFinding, lintTree, packageTokens } from "./lint-ports-lib.ts";
import { PACKAGE_DIR, PACKAGE_SRC_DIR } from "./paths.ts";

const findings = lintTree(PACKAGE_SRC_DIR, packageTokens(PACKAGE_DIR));
for (const finding of findings) console.error(formatFinding(finding));
if (findings.length > 0) process.exit(1);
console.log("forge-solid: no React-to-Solid traps, no undefined tokens");
