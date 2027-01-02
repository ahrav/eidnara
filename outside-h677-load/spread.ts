// Seat h677: the same day asked three times on the same state: how far the medians of one ask lie apart.
import { readFileSync } from "node:fs";
const runs = process.argv.slice(2).map((p) => JSON.parse(readFileSync(p, "utf8")));
let worst = 0, worstKey = "", sum = 0, count = 0, saidDiff = 0;
const big: string[] = [];
for (const k of Object.keys(runs[0])) {
  const m = runs.map((r) => r[k].median_ms);
  if (runs.some((r) => r[k].said !== runs[0][k].said)) saidDiff++;
  const spread = (Math.max(...m) - Math.min(...m)) / Math.min(...m);
  sum += spread; count++;
  if (spread > worst) { worst = spread; worstKey = `${k} ${m.join("/")}`; }
  if (spread > 0.15) big.push(`${k} ${m.join("/")}`);
}
console.log(`asks ${count}; answers that differ between the runs ${saidDiff}; mean spread of the medians ${(100 * sum / count).toFixed(1)} %; worst ${(100 * worst).toFixed(0)} % (${worstKey})`);
console.log(`over 15 %: ${big.length}: ${big.slice(0, 14).join(" ; ")}`);
