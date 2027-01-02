import { readFileSync } from "node:fs";
const [aPath, bPath] = process.argv.slice(2);
const a = JSON.parse(readFileSync(aPath, "utf8")), b = JSON.parse(readFileSync(bPath, "utf8"));
let same = 0, sameSet = 0, differ = 0;
for (let i = 0; i < a.length; i++) {
  const x = a[i].contents ?? [], y = b[i]?.contents ?? [];
  if (JSON.stringify(x) === JSON.stringify(y)) same++;
  else if (JSON.stringify([...x].sort()) === JSON.stringify([...y].sort())) sameSet++;
  else { differ++; const xs = new Set(x), ys = new Set(y); console.log(`message ${i} (${a[i].tag}): ${x.filter((c: string) => !ys.has(c)).length} offered only on the first, ${y.filter((c: string) => !xs.has(c)).length} only on the second; target offered ${a[i].targetOffered} / ${b[i]?.targetOffered}`); }
}
console.log(`${same} of ${a.length} messages were offered the same reference memories in the same order, ${sameSet} the same set in another order, ${differ} another set; work ms median first ${a.map((o: any) => o.ms).sort((p: number, q: number) => p - q)[Math.floor(a.length / 2)].toFixed(0)}, second ${b.map((o: any) => o.ms).sort((p: number, q: number) => p - q)[Math.floor(b.length / 2)].toFixed(0)}`);
