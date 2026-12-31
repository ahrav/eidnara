#!/usr/bin/env bun
// Holds each reading of the records given against the values that were typed in the reading's place so far: a value in
// a block, in the tool mode's Read or in the task's result that was typed only in the other place of the same data root
// is a leak. Under `literal` both places hold the same values, so those sequences can show none and are counted apart.
//
//     bun leak.ts <record file>...
import { readFileSync } from "node:fs";

const value = (text: string) => text.split(" ").at(-1)?.replace(/\.$/, "") ?? "";
let readings = 0;
let blind = 0;
const leaks: string[] = [];
for (const file of process.argv.slice(2)) {
    const { sequence, readings: runs } = JSON.parse(readFileSync(file, "utf8"));
    const typed = new Map<string, Set<string>>();
    for (const [at, { run, before, after, read, resumed }] of runs.entries()) {
        const here = typed.get(run.place) ?? new Set<string>();
        typed.set(run.place, here);
        here.add(value(run.decision));
        here.add(value(run.correction));
        const held = [
            ...before.rules,
            ...after.rules,
            ...read.memories.map((memory: { summary?: string }) => memory.summary ?? ""),
            resumed.summary ?? "",
        ].filter((text: string) => text.length > 0);
        for (const text of held) {
            if (sequence.startsWith("literal")) blind += 1;
            else readings += 1;
            if (!here.has(value(text))) leaks.push(`${sequence} run ${at + 1}: ${text}`);
        }
    }
}
console.log(`${readings} lines of blocks, Reads and results held against their place, ${leaks.length} from the other place; ${blind} lines of the way literal, which can show none`);
for (const leak of leaks) console.log(leak);
