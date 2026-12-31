// nb.ts <root> <workspace> <count>: a neighbour workspace of <count> records, each with a marker of its own.
import { seed } from "./lib.ts";
const [root, workspace, count] = [process.argv[2], process.argv[3], Number(process.argv[4])];
const t0 = performance.now();
for (let rec = 1; rec <= count; rec++) {
  const summary = `nb${String(rec).padStart(5, "0")}x the neighbour's rule ${rec}: the tide table hangs by door ${rec}`;
  const written = seed(root, workspace, { put: { name: `nb${rec}`, memory: { category: "FACT", summary, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } });
  if ("refused" in written) throw new Error(written.refused);
}
console.log(JSON.stringify({ workspace, records: count, seconds: Number(((performance.now() - t0) / 1000).toFixed(2)) }));
