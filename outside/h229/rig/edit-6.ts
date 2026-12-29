// Edit of the cell: the variant "asis" leaves the user file as the product's own setup wrote it.
import { readFileSync, writeFileSync } from "node:fs";
const cell = "/data/tsw/tmp/h229.nEBdg8/rig/cell.ts";
let c = readFileSync(cell, "utf8");
const a = "const config = configOf(variant);\nwriteFileSync(userFile, `${JSON.stringify(config, null, 2)}\\n`);";
if (!c.includes(a)) throw new Error("missing");
c = c.replace(a, "const config = variant === \"asis\" ? (JSON.parse(readFileSync(userFile, \"utf8\")) as Record<string, unknown>) : configOf(variant);\nif (variant !== \"asis\") writeFileSync(userFile, `${JSON.stringify(config, null, 2)}\\n`);");
writeFileSync(cell, c);
console.log("edited");
