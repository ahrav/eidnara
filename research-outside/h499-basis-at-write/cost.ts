// Outside seat h499: what a write over pairs costs. A host holds n pairs that nobody corrects. In each round it makes,
// in an order drawn anew, three writes of a new record:
//   reads+put   the client rules as they stand: a Read of each pair, then the `put` (n + 1 lines);
//   put+basis   the prototype: one `put` that names the n pairs as its `basis` (1 line); left out on a build without it;
//   put         a `put` alone, which is what either way adds to.
// The milliseconds of a write count from the first line's write to the last answer's read, on this process's clock.
// The run also keeps the median of the plain `put` over each hundred rounds, since a store's writes are not equally
// fast through a run and the three writes of one round share its moment.
//
// bun cost.ts <out.json> [rounds=300] [seed=499] [sizes=1,4,16]
import { writeFileSync } from "node:fs";
import { bound, endDaemon, quantile, seeded, startedDaemon, HOST, type Pair } from "./rig";

const [out, roundsArg, seedArg, sizesArg] = process.argv.slice(2);
const rounds = Number(roundsArg ?? 300);
const random = seeded(Number(seedArg ?? 499));
const sizes = (sizesArg ?? "1,4,16").split(",").map(Number);

const root = await startedDaemon(`co-${process.pid}`);
const table: Record<string, unknown> = {};
try {
    const host = await bound(root, "ws-co", "p-1");
    // A build without the member refuses the line; an empty list is refused by both, since a request encodes back to its line.
    const first = await host.put("a probe record");
    const probe = await host.put("a probe of the member", [{ key: first.answer.key, revision: first.answer.revision }]);
    const hasBasis = probe.answer.refusal !== "malformed_request";
    for (const n of sizes) {
        const pairs: Pair[] = [];
        for (let j = 0; j < n; j++) {
            const put = await host.put(`cost record ${j} of ${n}`);
            if (put.answer.outcome !== "written") throw new Error(`put: ${put.line}`);
            pairs.push({ key: put.answer.key, revision: put.answer.revision });
        }
        const ms: Record<string, number[]> = { "reads+put": [], "put+basis": [], put: [] };
        const variants = hasBasis ? ["reads+put", "put+basis", "put"] : ["reads+put", "put"];
        for (let round = -10; round < rounds; round++) {
            const order = [...variants].sort(() => random() - 0.5);
            for (const variant of order) {
                const began = performance.now();
                if (variant === "reads+put") {
                    for (const pair of pairs) {
                        const read = await host.read(pair.key, pair.revision);
                        if (read.answer.outcome !== "content") throw new Error(`read: ${read.line}`);
                    }
                }
                const text = `made in round ${round} of size ${n} by ${variant}`;
                const put = await host.put(text, variant === "put+basis" ? pairs : undefined);
                if (put.answer.outcome !== "written") throw new Error(`${variant}: ${put.line}`);
                if (round >= 0) ms[variant].push(put.answeredAt - began);
            }
        }
        const row: Record<string, unknown> = {};
        for (const variant of variants) {
            row[variant] = {
                lines: variant === "reads+put" ? n + 1 : 1,
                p50: quantile(ms[variant], 0.5),
                p95: quantile(ms[variant], 0.95),
            };
        }
        const hundreds: number[] = [];
        for (let at = 0; at < ms.put.length; at += 100) hundreds.push(quantile(ms.put.slice(at, at + 100), 0.5));
        row.put_p50_by_hundred_rounds = hundreds;
        table[`n=${n}`] = row;
        console.log(`n=${n}`, JSON.stringify(row));
    }
    await host.close();
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify({ host: HOST, rounds, table }, null, 1) + "\n");
