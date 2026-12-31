#!/usr/bin/env bun
// Reads the records of h468-repeat.ts (the files <sequence>.json of the directories given) and prints, for each request
// that the walk captured, what stands in the block and what the session's own messages behind it state, held against the
// rule that stands in that place at that moment. A value that the messages state behind the block and that no longer
// stands is "stale".
//
//     bun goes-on.ts <records directory>...
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

interface Block { rules: string[]; changed: string[]; trace?: string[]; request?: string }
interface Reading {
    run: { first: string; place: string; noun: string; decision: string; correction: string };
    before: Block; after: Block; sessions: string[]; cleaned?: { way: string };
}
const value = (text: string) => text.split(" ").at(-1)?.replace(/\.$/, "") ?? "";
const rows: string[] = [];
const counts = new Map<string, [number, number, number]>();
for (const dir of process.argv.slice(2))
    for (const name of readdirSync(dir).filter((file) => file.endsWith(".json")).sort()) {
        const { sequence, readings } = JSON.parse(readFileSync(join(dir, name), "utf8")) as {
            sequence: string; readings: Reading[];
        };
        const mode = sequence.split(":").find((part) => part === "resumed" || part === "open") ?? "fresh";
        const nounOf = new Map<string, string>();
        for (const { run } of readings) for (const text of [run.decision, run.correction]) nounOf.set(value(text), run.noun);
        /** The value that stands for each subject in each place. */
        const stands = new Map<string, string>();
        readings.forEach(({ run, before, after, cleaned }, at) => {
            for (const [which, block, now] of [
                ["before", before, value(run.decision)],
                ["after", after, value(run.correction)],
            ] as const) {
                stands.set(`${run.place} ${run.noun}`, now);
                                const trace = block.trace ?? [];
                const close = trace.lastIndexOf("M:</project-memory>");
                const behind = trace
                    .slice(close + 1)
                    .filter((mark) => mark.startsWith("M:") && mark !== "M:question" && !mark.includes("project-memory"))
                    .map((mark) => mark.slice(2));
                // The last value that the session's own messages state of each subject, where it is not what stands.
                const last = new Map<string, string>();
                for (const v of behind) last.set(nounOf.get(v) ?? "", v);
                const stale = [...last]
                    .filter(([noun, v]) => stands.get(`${run.place} ${noun}`) !== v)
                    .map(([noun, v]) => {
                        const now = stands.get(`${run.place} ${noun}`) ?? "";
                        return now.startsWith("(") ? `${v} ${now}` : v;
                    });
                const inBlock = block.rules.map(value);
                const key = `${mode} ${which}`;
                const [all, withStale, told] = counts.get(key) ?? [0, 0, 0];
                counts.set(key, [all + 1, withStale + (stale.length > 0 ? 1 : 0), told + (block.changed.length > 0 ? 1 : 0)]);
                if (block.trace)
                    rows.push(
                        `| ${sequence} | ${at + 1} | ${which === "before" ? "second" : "first"} harness, ${which === "before" ? (run.first === "Pi" ? "OpenCode" : "Pi") : run.first}, ${run.place} | ${now} | ${inBlock.join(", ")} | ${behind.join(", ") || "none"} | ${stale.join(", ") || "none"} | ${block.changed.length} |`,
                    );
            }
            // Behind the run the person took its rule out: nothing stands for the subject there.
            if (cleaned) stands.set(`${run.place} ${run.noun}`, `(${cleaned.way})`);
        });
    }
console.log("| sequence | run | reader | stands | the block's rules | the session's own messages behind the block state, in their order | the last of a subject that is not what stands | lines of change |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- |");
for (const row of rows) console.log(row);
console.log("");
for (const [key, [all, withStale, told]] of [...counts].sort())
    console.log(`${key}: ${all} requests, ${withStale} in which the last sentence of the user's on a subject, behind the block, is not what stands, ${told} with a line of change`);
