// Seat h525: hands in, as references of `host_references` under one principal, every record that the remote holds at
// one instant, each with its key, its revision then and its metadata then (the title and the state; no content), the
// oldest record first, each at order 1. Writes the host's own list of what it handed in (its ledger).
// Run: bun handin.ts <program> <principal> <instant ISO> <ledger file>
import { writeFileSync } from "node:fs";
import { Gateway, copyAt, records } from "./lib";

const [program, principal, iso, out] = process.argv.slice(2);
if (!program || !principal || !iso || !out) throw new Error("usage: bun handin.ts <program> <principal> <instant ISO> <ledger file>");
const instant = Date.parse(iso) / 1000;
const gateway = new Gateway(program);
const bound = await gateway.bind(principal, `${principal}-handin`, ["memory", "host_records", "host_references"], ["find", "read", "write"]);
const ledger: Record<string, { revision: number; order: number; fields: string[] }> = {};
const times: number[] = [];
const outcomes: Record<string, number> = {};
const started = performance.now();
for (const record of [...records].reverse()) {
    const copy = copyAt(record, instant);
    if (!copy) continue;
    const refer = { key: copy.key, revision: copy.revision, order: 1, fields: copy.meta };
    const [got, ms] = await gateway.send({ write: { request_id: `w-${copy.number}`, handle: bound.handle, source: "host_references", write_id: `${principal}-${copy.key}-1`, deadline_ms: 5000, refer } });
    outcomes[got.outcome ?? got.refusal] = (outcomes[got.outcome ?? got.refusal] ?? 0) + 1;
    if (got.outcome !== "written") throw new Error(`${copy.key}: ${JSON.stringify(got)}`);
    ledger[copy.key] = { revision: copy.revision, order: 1, fields: copy.meta };
    times.push(ms);
}
await gateway.end();
times.sort((a, b) => a - b);
writeFileSync(out, `${JSON.stringify({ principal, instant: iso, ledger })}\n`);
console.log(`${principal}: ${times.length} references handed in as of ${iso} in ${((performance.now() - started) / 1000).toFixed(1)} s; ` +
    `a refer's time: median ${times[times.length >> 1].toFixed(2)} ms, 95th ${times[Math.floor(times.length * 0.95)].toFixed(2)} ms; outcomes ${JSON.stringify(outcomes)}`);
