import fs from "node:fs";
import path from "node:path";
import { stripTypeScriptTypes } from "node:module";
import { fileURLToPath } from "node:url";

const __dirname: string = path.dirname(fileURLToPath(import.meta.url));
const srcPath: string = path.resolve(__dirname, "..", "src", "cli.ts");
const outPath: string = path.resolve(__dirname, "..", "bin", "prism.mjs");

const tsSource: string = fs.readFileSync(srcPath, "utf8");
const jsBody: string = stripTypeScriptTypes(tsSource).trimStart();

fs.mkdirSync(path.dirname(outPath), { recursive: true });
fs.writeFileSync(outPath, `#!/usr/bin/env node\n${jsBody}`);
console.log("[prism-cli] Built bin/prism.mjs from src/cli.ts");
