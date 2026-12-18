// Regenerate packages/forge-solid/src/generated/css.ts from the package's CSS.
//   pnpm css-module
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { buildCssModule } from "./css-module-lib.ts";
import { CSS_MODULE_PATH, PACKAGE_DIR } from "./paths.ts";

mkdirSync(dirname(CSS_MODULE_PATH), { recursive: true });
writeFileSync(CSS_MODULE_PATH, buildCssModule(PACKAGE_DIR));
console.log(`wrote ${CSS_MODULE_PATH}`);
