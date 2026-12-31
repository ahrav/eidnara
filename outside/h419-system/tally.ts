// The outside seat h419's sums over its plans: for each switch the runs, the task cells and those on which the
// count of the control arm and the arm with the switch off agree; the cells on which they part, by kind; and the
// two bounds that the count gives where it holds: that no more answers turn than the count held alone, and that
// nothing turns where the count held nothing.
//
//   bun outside/h419-system/tally.ts <directory of the runs> <plan> [<plan> ...] [--hint-of-fold]
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { type Held, heldBy, planOf } from "./attribute";
import { type Cell, cellsOf } from "./table";

const [root = "", ...names] = process.argv.slice(2).filter((word) => !word.startsWith("--"));
const key = ({ age, task }: Cell) => `${age} ${task}`;
interface Sum {
    runs: number;
    cells: number;
    agree: number;
    another: number;
    history: number;
    fed: number;
    /** Runs in which more answers turned than the count held alone, and runs in which something turned where it held nothing. */
    over: number;
    fromNothing: number;
}
const sums = new Map<string, Sum>();
const sumOf = (name: string) => {
    const sum = sums.get(name) ?? {
        runs: 0,
        cells: 0,
        agree: 0,
        another: 0,
        history: 0,
        fed: 0,
        over: 0,
        fromNothing: 0,
    };
    sums.set(name, sum);
    return sum;
};
for (const name of names) {
    const plan = planOf(name);
    if (!plan) throw new Error(`no plan ${name}`);
    const controlDir = join(root, plan.control);
    const labels = JSON.parse(readFileSync(join(controlDir, "labels.json"), "utf8"))
        .tasks as Record<string, { required: string | null }>;
    const control = cellsOf(controlDir).filter(({ means }) => means === "eidnara");
    const model = JSON.parse(readFileSync(join(controlDir, "run.json"), "utf8")).policy as string;
    const carried = new Map<string, Held[]>(
        control.map((cell) => {
            const value = labels[cell.task]?.required ?? null;
            return [key(cell), value === null ? [] : heldBy(controlDir, cell, value)];
        }),
    );
    for (const off of plan.arms) {
        for (const run of [off.run, ...(off.second ? [off.second] : [])]) {
            const dir = join(root, run);
            if (!existsSync(join(dir, "scores.json"))) continue;
            const arm = cellsOf(dir).filter(({ means }) => means === "eidnara");
            const switchName = off.name.replace(/ \(.*$/, "").replace(/ off$/, "");
            let alone = 0;
            let some = 0;
            let turned = 0;
            for (const sum of [
                sumOf(switchName),
                sumOf(`all, ${model === "earn" ? "searching" : "default branch's"} model`),
                sumOf("all"),
            ]) {
                sum.runs++;
                alone = 0;
                some = 0;
                turned = 0;
                for (const cell of control) {
                    const held = carried.get(key(cell)) ?? [];
                    const there = arm.find((other) => key(other) === key(cell));
                    const closes = cell.right && held.some(off.closes);
                    const willTurn = closes && held.every(off.closes);
                    const didTurn = cell.right && there !== undefined && !there.right;
                    some += Number(closes);
                    alone += Number(willTurn);
                    turned += Number(didTurn);
                    sum.cells++;
                    if (willTurn === didTurn) sum.agree++;
                    else if (didTurn) sum.fed++;
                    else {
                        const value = labels[cell.task]?.required ?? "";
                        const now = there ? heldBy(dir, there, value) : [];
                        if (now.some(({ road }) => road === "history")) sum.history++;
                        else sum.another++;
                    }
                }
                sum.over += Number(turned > alone);
                sum.fromNothing += Number(some === 0 && turned > 0);
            }
        }
    }
}
console.log(
    "| switch off | runs | cells that agree | part: another carrier takes the place | part: the harness's history takes the place | part: turned though the count named another carrier or none | runs in which more turned than the count held alone | runs in which something turned where the count held nothing |",
);
console.log("|---|---|---|---|---|---|---|---|");
for (const [name, sum] of sums) {
    console.log(
        `| ${name} | ${sum.runs} | ${sum.agree} of ${sum.cells} | ${sum.another} | ${sum.history} | ${sum.fed} | ${sum.over} | ${sum.fromNothing} |`,
    );
}
