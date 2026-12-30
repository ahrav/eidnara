// Seat h299: a story's second run held against its first, cell for cell: bun repeat.ts [out dir name]
// For each run <name>-r beside <name>: the lines of table.ts (owner on disk and the readers at each step) of both,
// and each line that differs.
import { spawnSync } from "node:child_process";
const S = "/data/tsw/tmp/h299.VbNU";
const dir = process.argv[2] ?? "out";
const table = spawnSync("/usr/bin/bun", [`${S}/rig/table.ts`, dir], { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 }).stdout;
const runs = new Map<string, string[]>();
let current = "";
for (const line of table.split("\n")) {
    const head = /^# (\S+):/.exec(line);
    if (head) {
        current = head[1] as string;
        runs.set(current, []);
    } else if (/^zq/.test(line) && current) runs.get(current)?.push(line.replace(/; waits in queue of [^|;]+/g, "").replace(/owner: waits in queue of [^|;]+/, "owner: no row").replace(/\s*\|\s*/, " | ").replace(/(\[last-typed[^\]]*\]) owner: [^|]*\|/, "$1 |"));
}
let same = 0;
let differ = 0;
let pairs = 0;
for (const [name, lines] of runs) {
    if (!name.endsWith("-r")) continue;
    const first = runs.get(name.slice(0, -2));
    if (!first) continue;
    pairs += 1;
    for (let i = 0; i < Math.max(lines.length, first.length); i++) {
        if (lines[i] === first[i]) same += 1;
        else {
            differ += 1;
            console.log(`${name}:\n  first:  ${first[i]}\n  second: ${lines[i]}`);
        }
    }
}
console.log(`${pairs} pairs of runs, ${same} lines the same, ${differ} lines that differ`);
