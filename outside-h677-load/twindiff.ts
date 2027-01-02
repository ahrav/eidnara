import { readFileSync } from "node:fs";
const [aPath, bPath, maxText] = process.argv.slice(2);
const a = JSON.parse(readFileSync(aPath, "utf8")), b = JSON.parse(readFileSync(bPath, "utf8"));
let shown = 0;
for (const k of Object.keys(a)) {
  const x: string[] = a[k], y: string[] = b[k] ?? [];
  if (JSON.stringify(x) === JSON.stringify(y)) continue;
  const at = x.findIndex((line, i) => line !== y[i]);
  const setEqual = JSON.stringify([...x].sort()) === JSON.stringify([...y].sort());
  console.log(`DIFF ${k}: ${x.length - 1} / ${y.length - 1} results; first difference at place ${at}; same set in another order: ${setEqual}`);
  if (shown++ < Number(maxText ?? 3)) {
    for (let i = Math.max(1, at - 1); i < Math.min(x.length, at + 3); i++) console.log(`   [${i}] first:  ${(x[i] ?? "").slice(0, 150)}\n   [${i}] second: ${(y[i] ?? "").slice(0, 150)}`);
    const xs = new Set(x), ys = new Set(y);
    console.log(`   only first: ${x.filter((l) => !ys.has(l)).length}; only second: ${y.filter((l) => !xs.has(l)).length}`);
    for (const l of x.filter((l) => !ys.has(l)).slice(0, 2)) console.log(`     only first: ${l.slice(0, 170)}`);
    for (const l of y.filter((l) => !xs.has(l)).slice(0, 2)) console.log(`     only second: ${l.slice(0, 170)}`);
  }
}
