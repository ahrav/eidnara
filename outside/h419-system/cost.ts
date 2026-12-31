// The outside seat h419's count of what each carrier puts into a task's last request: for each arm with a carriers'
// file, the bytes of each part summed over the arm's tasks, and each part's share of all parts. A part's bytes are
// those of its text as UTF-8; the driver's own estimate of tokens is the bytes of a whole request over 2.4.
//
//   bun outside/h419-system/cost.ts <run directory> [<run directory> ...]
import { existsSync, readdirSync } from "node:fs";
import { basename, join } from "node:path";
import { carriedOf } from "./table";

console.log(
    "| run | arm | tasks | carrier | bytes over the tasks | bytes a task | share of the parts |",
);
console.log("|---|---|---|---|---|---|---|");
for (const dir of process.argv.slice(2)) {
    if (!existsSync(join(dir, "scores.json"))) continue;
    const records = readdirSync(join(dir, "records")).filter((name) => name.endsWith(".jsonl"));
    for (const name of records.sort()) {
        const lines = [...carriedOf(dir, name)].map(([task, parts]) => ({ task, parts }));
        if (lines.length === 0) continue;
        const bytes = new Map<string, number>();
        for (const { parts } of lines) {
            for (const { carrier, text } of parts) {
                bytes.set(carrier, (bytes.get(carrier) ?? 0) + Buffer.byteLength(text));
            }
        }
        const all = [...bytes.values()].reduce((sum, of) => sum + of, 0);
        for (const [carrier, of] of bytes) {
            console.log(
                `| ${basename(dir)} | ${name.replace(".jsonl", "")} | ${lines.length} | ${carrier} | ${of} | ${Math.round(of / lines.length)} | ${((100 * of) / all).toFixed(1)}% |`,
            );
        }
    }
}
