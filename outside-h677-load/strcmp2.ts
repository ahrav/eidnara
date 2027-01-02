import { readFileSync } from "node:fs";
const [aPath, bPath] = process.argv.slice(2);
const a = JSON.parse(readFileSync(aPath, "utf8")), b = JSON.parse(readFileSync(bPath, "utf8"));
const strip = (s: string) => s.replace(/\/(workspace|principal)/g, "");
let v1same = 0, v1diff = 0, v2same = 0, v2diff = 0;
for (const k of Object.keys(a)) {
  const isV1 = / v1 /.test(k);
  const same = isV1 ? a[k] === b[k] : strip(a[k]) === strip(b[k]);
  if (isV1) same ? v1same++ : v1diff++; else same ? v2same++ : v2diff++;
  if (!same && v1diff + v2diff <= 4) console.log(`DIFF ${k}\n  first:  ${a[k].slice(0, 300)}\n  second: ${b[k].slice(0, 300)}`);
}
console.log(`asks under version 1: ${v1same} equal, ${v1diff} differ; asks that the second binds under version 2 (compared without the provenance member): ${v2same} equal, ${v2diff} differ`);
