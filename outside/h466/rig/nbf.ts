// nbf.ts <root> <workspace> <records> <tag> <stop-file> <out.json>: a neighbour that reads: through one bound
// gateway, a Find for one of its records' markers and a Read of the result every 100 ms, the pair timed, until
// <stop-file> stands (and for 30 pairs at least). It counts each pair that did not give the record's text.
import { Gateway } from "./lib.ts";
import { existsSync } from "node:fs";
const [root, workspace, recordsText, tag, stop, out] = process.argv.slice(2);
const records = Number(recordsText);
const gateway = await Gateway.open(root, workspace);
const times: number[] = [];
let wrong = 0;
for (let n = 1; n <= 30 || !existsSync(stop); n++) {
  const rec = 1 + (n % records);
  const t0 = performance.now();
  const served = await gateway.served(`nb${String(rec).padStart(5, "0")}x`);
  const ms = performance.now() - t0;
  times.push(Number(ms.toFixed(2)));
  if (!(served.length === 1 && served[0].summary.includes(`the neighbour's rule ${rec}:`))) wrong++;
  if (ms < 100) await Bun.sleep(100 - ms);
}
await gateway.close();
const sorted = [...times].sort((a, b) => a - b);
const at = (share: number) => sorted[Math.min(sorted.length - 1, Math.floor(share * sorted.length))];
await Bun.write(out, JSON.stringify(times));
console.log(JSON.stringify({ tag, finds_with_their_reads: times.length, median_ms: at(0.5), p95_ms: at(0.95), longest_ms: sorted[sorted.length - 1], over_10_ms: times.filter((ms) => ms > 10).length, not_the_records_text: wrong }));
