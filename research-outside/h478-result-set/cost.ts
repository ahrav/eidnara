// Outside seat h478: what a refresh of a held result costs. On a seeded root whose daemon runs, a host holds the
// result of a Find and then, round by round, (A) sends the Find anew, (B) sends a Read of each held pair, as the
// client rules give, (C) where the build serves it, sends the Find with the state it expects, and (D) sends a Find
// with no term, which reads no record: the floor of one line through the gateway.
//
//   H478_SCRATCH=<scratch> bun cost.ts <root name> <out.json> [rounds]
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { bound, median, SCRATCH } from "./rig";
import { pairsOf, refresh } from "./held";

const [name, out, roundsText = "30"] = process.argv.slice(2);
const rounds = Number(roundsText);
const root = join(SCRATCH, name);
const host = await bound(root, "ws-cost", "p-1");
const table: unknown[] = [];
// Right behind a start the store may not be read yet: a Find then reports `unavailable`.
for (let tries = 0; tries < 600; tries++) {
    const probe = await host.find("harbor", 1);
    if (probe.answer.sources[0].outcome !== "unavailable") break;
    await new Promise((done) => setTimeout(done, 200));
}
const spread = (values: number[]) => {
    const sorted = [...values].sort((a, b) => a - b);
    return { median: median(values), least: sorted[0], most: sorted[sorted.length - 1] };
};
for (const query of ["harbor", "lighthouse"]) {
    for (const limit of [1, 10, 32]) {
        // With `H478_EXPECTS=1` the build is the prototype's: the first Find asks for the state's word by the empty one.
        const found = await host.find(query, limit, process.env.H478_EXPECTS === "1" ? { expected_state: "" } : {});
        const held = pairsOf(found);
        const state: string | undefined = found.answer.state;
        const ms = { find: [] as number[], reads: [] as number[], expected: [] as number[], floor: [] as number[] };
        const bytes = { find: 0, reads: 0, expected: 0, floor: 0 };
        let unchanged = 0;
        for (let round = 0; round < rounds; round++) {
            const again = await host.find(query, limit);
            ms.find.push(again.ms);
            bytes.find = again.sent + again.received;
            const read = await refresh(host, held);
            if (read.told) throw new Error("the store moved under the measurement");
            ms.reads.push(read.ms);
            bytes.reads = read.sent + read.received;
            if (state !== undefined) {
                const expected = await host.find(query, limit, { expected_state: state });
                ms.expected.push(expected.ms);
                bytes.expected = expected.sent + expected.received;
                if (expected.answer.sources.every((report: any) => report.outcome === "unchanged")) unchanged++;
            }
            const floor = await host.find("", limit);
            ms.floor.push(floor.ms);
            bytes.floor = floor.sent + floor.received;
        }
        const line = {
            root: name,
            query,
            limit,
            held: held.length,
            report: found.answer.sources,
            rounds,
            new_find_ms: spread(ms.find),
            new_find_bytes: bytes.find,
            reads_ms: spread(ms.reads),
            reads_bytes: bytes.reads,
            expected_ms: state === undefined ? null : spread(ms.expected),
            expected_bytes: state === undefined ? null : bytes.expected,
            expected_unchanged: state === undefined ? null : unchanged,
            no_term_find_ms: spread(ms.floor),
            no_term_find_bytes: bytes.floor,
        };
        table.push(line);
        const show = (s: { median: number; least: number; most: number }) =>
            `${s.median.toFixed(2)} (${s.least.toFixed(2)}..${s.most.toFixed(2)})`;
        console.log(
            `${name} ${query.padEnd(10)} limit ${String(limit).padStart(2)} held ${String(held.length).padStart(2)} | new Find ${show(line.new_find_ms)} ms ${bytes.find} B | ${held.length} Reads ${show(line.reads_ms)} ms ${bytes.reads} B | ` +
                (line.expected_ms ? `expected state ${show(line.expected_ms)} ms ${bytes.expected} B, unchanged ${unchanged}/${rounds} | ` : "") +
                `no-term Find ${show(line.no_term_find_ms)} ms`,
        );
    }
}
await host.close();
writeFileSync(out, JSON.stringify(table, null, 1) + "\n");
