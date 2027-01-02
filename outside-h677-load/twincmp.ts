import { readFileSync } from "node:fs";
const [aPath, bPath] = process.argv.slice(2);
const a = JSON.parse(readFileSync(aPath, "utf8")), b = JSON.parse(readFileSync(bPath, "utf8"));
let same = 0, differ = 0, results = 0;
for (const k of Object.keys(a)) {
  const x = JSON.stringify(a[k]), y = JSON.stringify(b[k]);
  results += a[k].length - 1;
  if (x === y) same++; else { differ++; console.log(`DIFF ${k}\n  first:  ${a[k].slice(0, 3).join(" || ").slice(0, 400)}\n  second: ${(b[k] ?? []).slice(0, 3).join(" || ").slice(0, 400)}`); }
}
console.log(`${same} asks equal in every result, ${differ} differ; ${results} results compared by revision, label, scope, read outcome and text`);
