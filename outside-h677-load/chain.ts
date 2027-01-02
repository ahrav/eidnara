// Seat h677: the time of a Find and a Read of one record as its corrections grow.
import { Gateway, median, reports } from "./lib";
const [root] = process.argv.slice(2);
const g = new Gateway(root);
await g.bind("chain-ws", "alice");
let w = await g.write("chain-put", { put: { content: { category: "CONFIG_VALUES", summary: "the chainword timeout is 0 seconds", rationale: "" } } });
const key0 = w.answer.key;
let n = 0;
async function measure() {
  const f: number[] = [], r: number[] = [], old: number[] = [];
  let said = "";
  for (let i = 0; i < 9; i++) {
    const a = await g.find("chainword", 32); f.push(a.ms); said = `${(a.answer.results ?? []).map((x: any) => x.key === key0 ? "key@" + x.revision : "other")} ${reports(a.answer)}`;
    const b = await g.read(w.answer.key, w.answer.revision); r.push(b.ms);
    const c = await g.read(key0, 1); old.push(c.ms); said += i === 0 ? ` | read head ${b.answer.outcome}, read first revision ${c.answer.outcome}` : "";
  }
  console.log(`${n} corrections: find ${median(f).toFixed(2)} ms, read head ${median(r).toFixed(2)} ms, read of the first revision ${median(old).toFixed(2)} ms; ${said.slice(0, 160)}`);
}
await measure();
for (const target of [10, 100, 730, 2000, 5000]) {
  const t0 = performance.now();
  while (n < target) {
    n++;
    w = await g.write(`chain-cor-${n}`, { correct: { key: w.answer.key, revision: w.answer.revision, content: { category: "CONFIG_VALUES", summary: `the chainword timeout is ${n} seconds`, rationale: "" } } });
    if (w.answer.outcome !== "written") { console.log(JSON.stringify(w.answer)); break; }
  }
  console.log(`  (writes to ${target}: ${((performance.now() - t0) / 1000).toFixed(1)} s)`);
  await measure();
}
await g.close();
