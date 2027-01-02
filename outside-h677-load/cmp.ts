// Compare two day files: which asks said something else, and the times side by side.
import { readFileSync } from "node:fs";
const [aPath, bPath, mode] = process.argv.slice(2);
const a = JSON.parse(readFileSync(aPath, "utf8")), b = JSON.parse(readFileSync(bPath, "utf8"));
let differ = 0, same = 0;
for (const k of Object.keys(a)) {
  if (!(k in b)) { console.log(`ONLY-IN-FIRST ${k}`); continue; }
  if (a[k].said !== b[k].said) { differ++; console.log(`DIFF ${k}\n  before: ${a[k].said.slice(0, 600)}\n  after:  ${b[k].said.slice(0, 600)}`); } else same++;
}
console.log(`${differ} asks said something else, ${same} said the same`);
if (mode === "times") for (const k of Object.keys(a)) if (k in b) console.log(`${k}\t${a[k].median_ms}\t${b[k].median_ms}\t${(b[k].median_ms / a[k].median_ms).toFixed(2)}x`);
