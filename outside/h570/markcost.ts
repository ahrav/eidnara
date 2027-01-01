// Seat h570: what the mark's own write costs. Under one principal: 100 `refer`s of new keys (a first hand-in each), then
// 100 `refer`s of the mark at rising positions, each of which overwrites the mark ahead of it.
// Run: bun markcost.ts <program> <principal>
import { Gateway, MARK_KEY } from "./lib";
const [program, principal] = process.argv.slice(2);
const gateway = new Gateway(program);
const bound = await gateway.bind(principal, `${principal}-markcost`, ["memory", "host_records", "host_references"], ["find", "read", "write"]);
const quant = (values: number[], at: number) => [...values].sort((a, b) => a - b)[Math.min(values.length - 1, Math.floor(values.length * at))];
const stamp = Date.now();
const fresh: number[] = [], marks: number[] = [];
for (let at = 0; at < 100; at++) {
    const [got, ms] = await gateway.send({ write: { request_id: `n${at}`, handle: bound.handle, source: "host_references", write_id: `${principal}-n-${stamp}-${at}`, deadline_ms: 5000, refer: { key: `cost/${stamp}/${at}`, revision: 1, order: 1, fields: ["a record of the cost run", "state: open"] } } });
    if (got.outcome !== "written") throw new Error(JSON.stringify(got));
    fresh.push(ms);
}
for (let at = 0; at < 100; at++) {
    const position = 1_000_000 + Math.floor(stamp / 1000) * 1000 + at;
    const [got, ms] = await gateway.send({ write: { request_id: `m${at}`, handle: bound.handle, source: "host_references", write_id: `${principal}-m-${stamp}-${at}`, deadline_ms: 5000, refer: { key: MARK_KEY, revision: position % 9_000_000, order: position, fields: [] } } });
    if (got.outcome !== "written") throw new Error(JSON.stringify(got));
    marks.push(ms);
}
await gateway.end();
console.log(`${principal}: a refer of a new key: median ${quant(fresh, 0.5).toFixed(2)} ms, 95th ${quant(fresh, 0.95).toFixed(2)} ms over ${fresh.length}; a refer of the mark over the one ahead of it: median ${quant(marks, 0.5).toFixed(2)} ms, 95th ${quant(marks, 0.95).toFixed(2)} ms over ${marks.length}`);
