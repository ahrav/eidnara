// nbw.ts <root> <workspace> <tag> <stop-file> <out.json>: a neighbour that writes: one seeding `put` every 100 ms,
// each timed from its start to its printed pair, until <stop-file> stands (and for 30 statements at least).
import { seed } from "./lib.ts";
import { existsSync } from "node:fs";
const [root, workspace, tag, stop, out] = process.argv.slice(2);
const times: number[] = [];
const started = performance.now();
for (let n = 1; n <= 30 || !existsSync(stop); n++) {
  const t0 = performance.now();
  const summary = `nbw${tag} the neighbour writes its rule ${n}: the tide table hangs by door ${n}`;
  const written = seed(root, workspace, { put: { name: `nbw-${tag}-${n}`, memory: { category: "FACT", summary, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } });
  if ("refused" in written) throw new Error(written.refused);
  const ms = performance.now() - t0;
  times.push(Number(ms.toFixed(1)));
  if (ms < 100) await Bun.sleep(100 - ms);
}
const sorted = [...times].sort((a, b) => a - b);
const at = (share: number) => sorted[Math.min(sorted.length - 1, Math.floor(share * sorted.length))];
await Bun.write(out, JSON.stringify(times));
console.log(JSON.stringify({ tag, statements: times.length, seconds: Number(((performance.now() - started) / 1000).toFixed(1)), median_ms: at(0.5), p95_ms: at(0.95), longest_ms: sorted[sorted.length - 1], over_100_ms: times.filter((ms) => ms > 100).length, over_1000_ms: times.filter((ms) => ms > 1000).length }));
