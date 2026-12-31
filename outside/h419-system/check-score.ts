// The outside seat h419's check of the scorer's count against the kit's own: for each arm of each run whose rows
// state their parts, the score `carried` of `eval_runner compare-score` beside the count that `table.ts` makes from
// the same rows and the run's labels by the same rule.
//
//   bun outside/h419-system/check-score.ts <directory of the runs>
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { cellsOf } from "./table";

const [root = ""] = process.argv.slice(2);
let arms = 0;
let same = 0;
let stated = 0;
for (const name of readdirSync(root).sort()) {
    const dir = join(root, name);
    // A run of the seat's first form holds its parts beside the records, and its scores were written before the
    // scorer counted.
    if (!existsSync(join(dir, "scores.json")) || existsSync(join(dir, "carriers"))) continue;
    const scores: {
        harness: string;
        age: string;
        means: string;
        carried?: Record<string, { alone: number; with_others: number }>;
    }[] = JSON.parse(readFileSync(join(dir, "scores.json"), "utf8")).scores;
    const cells = cellsOf(dir);
    for (const score of scores) {
        const rows = cells.filter(
            (cell) =>
                cell.harness === score.harness &&
                cell.age === score.age &&
                cell.means === score.means,
        );
        // An arm without Eidnara states no parts; a task with nothing settled has an empty list in every arm.
        if (!score.means.startsWith("eidnara")) continue;
        arms++;
        const counted: Record<string, { alone: number; with_others: number }> = {};
        for (const { right, holders } of rows) {
            if (!right || !holders) continue;
            for (const carrier of holders) {
                const count = counted[carrier] ?? { alone: 0, with_others: 0 };
                counted[carrier] = count;
                if (holders.length === 1) count.alone++;
                else count.with_others++;
            }
        }
        const sorted = (value: object) => JSON.stringify(Object.entries(value).sort());
        if (score.carried) stated++;
        if (sorted(score.carried ?? {}) === sorted(counted)) same++;
        else
            console.log(
                `${name} ${score.harness} ${score.age} ${score.means}: the scorer ${sorted(score.carried ?? {})}, the kit ${sorted(counted)}`,
            );
    }
}
console.log(
    `${arms} arms whose rows state their parts; the scorer writes a count for ${stated}; the scorer's count and the kit's are the same for ${same}.`,
);
