// What the trail costs a request end to end: one binary, the switch off, on and off again, in turn, five rounds each.
// Each round: a grantee of ws-arch (2,003 records), 3,000 Reads of one record and 300 Finds, in windows; the
// gateway's own `duration_us` (take-up to the flush of the answer) of each, from its log, and the log's bytes a line.
// Usage: bun trail-cost.ts <binary> <out file>
import { appendFileSync, statSync } from "node:fs";
import { grantee, findLine, readLine } from "./wire";

const [bin, out] = process.argv.slice(2);
const root = "/data/tsw/tmp/h588.M4aabc/d1";
const arms: [string, Record<string, string> | undefined][] = [
    ["off", undefined],
    ["on", { EIDNARA_GATEWAY_TRAIL: "1" }],
    ["off-again", undefined],
];
const med = (xs: number[]) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)];
const mean = (xs: number[]) => xs.reduce((a, b) => a + b, 0) / xs.length;

for (let round = 0; round < 5; round++) {
    for (const [arm, env] of arms) {
        const g = await grantee(root, { own: "ws-bob", granted: "ws-arch", principal: "bob", tag: `trail-${arm}`, bin, env });
        const found = await g.gw.ask(findLine(g.handle, "zorvath", [g.alias], "warm"));
        const first = found.json.results[0];
        const started = performance.now();
        for (let sent = 0; sent < 3000; sent += 100) {
            const have = g.gw.answers.length;
            g.gw.send(Array.from({ length: 100 }, (_, i) => readLine(g.handle, g.alias, first.key, first.revision, `r-${sent + i}`)));
            await g.gw.until(have + 100);
        }
        const readsMs = performance.now() - started;
        const mid = performance.now();
        for (let sent = 0; sent < 300; sent += 10) {
            const have = g.gw.answers.length;
            g.gw.send(Array.from({ length: 10 }, (_, i) => findLine(g.handle, "zorvath", [g.alias], `f-${sent + i}`)));
            await g.gw.until(have + 10);
        }
        const findsMs = performance.now() - mid;
        g.gw.closeInput();
        await g.gw.exit();
        const log = g.gw.log();
        const reads = log.filter((l) => typeof l.request_id === "string" && l.request_id.startsWith("r-")).map((l) => l.duration_us as number);
        const finds = log.filter((l) => typeof l.request_id === "string" && l.request_id.startsWith("f-")).map((l) => l.duration_us as number);
        const row = {
            round,
            arm,
            reads: reads.length,
            read_duration_us_median: med(reads),
            read_duration_us_mean: +mean(reads).toFixed(1),
            reads_wall_us_each: +((readsMs * 1000) / 3000).toFixed(1),
            finds: finds.length,
            find_duration_us_median: med(finds),
            find_duration_us_mean: +mean(finds).toFixed(1),
            finds_wall_us_each: +((findsMs * 1000) / 300).toFixed(1),
            log_bytes_a_line: +(statSync(g.gw.logPath).size / log.length).toFixed(1),
        };
        appendFileSync(out, JSON.stringify(row) + "\n");
        console.log(JSON.stringify(row));
    }
}
