import { readFileSync } from "node:fs";
const [aPath, bPath, max] = process.argv.slice(2);
const a = JSON.parse(readFileSync(aPath, "utf8")), b = JSON.parse(readFileSync(bPath, "utf8"));
let same = 0, differ = 0;
for (const k of Object.keys(a)) {
  if (a[k] === b[k]) same++; else { differ++; if (differ <= Number(max ?? 6)) console.log(`DIFF ${k}\n  first:  ${String(a[k]).slice(0, 330)}\n  second: ${String(b[k]).slice(0, 330)}`); }
}
console.log(`${same} asks equal, ${differ} differ`);
