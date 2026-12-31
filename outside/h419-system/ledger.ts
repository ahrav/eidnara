// The outside seat h419's ledger of a plan: for each switch, what the one control arm's carriers say that the
// capability held (the right answers whose value it held alone, and with others), and what the arm with the switch
// off says (the answers that turned, and the input tokens over the tasks and over the history turns beside the
// control's), summed over the fresh and the aged project.
//
//   bun outside/h419-system/ledger.ts <directory of the runs> <plan> [--hint-of-fold]
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { type Held, heldBy, planOf } from "./attribute";
import { type Cell, cellsOf } from "./table";

const [root = "", planName = ""] = process.argv.slice(2);
const plan = planOf(planName);
if (!plan) throw new Error("usage: ledger.ts <runs> <plan>");
const dirOf = (run: string) => join(root, run);
const labels = JSON.parse(readFileSync(join(dirOf(plan.control), "labels.json"), "utf8"))
    .tasks as Record<string, { required: string | null }>;
const armOf = (run: string) => cellsOf(dirOf(run)).filter(({ means }) => means === "eidnara");
const control = armOf(plan.control);
const key = ({ age, task }: Cell) => `${age} ${task}`;
const held = new Map<string, Held[]>(
    control.map((cell) => {
        const value = labels[cell.task]?.required ?? null;
        return [key(cell), value === null ? [] : heldBy(dirOf(plan.control), cell, value)];
    }),
);
function tokens(run: string) {
    const rows = armOf(run);
    const work: { means: string; workTurns: { estimatedInputTokens: number }[] }[] = JSON.parse(
        readFileSync(join(dirOf(run), "work.json"), "utf8"),
    );
    return {
        tasks: rows.reduce((sum, cell) => sum + cell.tokensIn, 0),
        history: work
            .filter(({ means }) => means === "eidnara")
            .flatMap(({ workTurns }) => workTurns)
            .reduce((sum, { estimatedInputTokens }) => sum + estimatedInputTokens, 0),
    };
}
const percent = (now: number, base: number) =>
    `${now >= base ? "+" : ""}${((100 * (now - base)) / base).toFixed(1)}%`;
const base = tokens(plan.control);
const right = control.filter(({ right }) => right);
const valued = control.filter(({ task }) => labels[task]?.required !== null);
const own = right.filter((cell) =>
    (held.get(key(cell)) ?? []).some(({ road }) => road === "history"),
);
console.log(
    `Plan ${planName}, control ${plan.control}: ${right.length} of ${control.length} right; of the ${valued.length} tasks with a value the harness's own history held ${own.length}; ${base.tasks} input tokens over the tasks, ${base.history} over the history turns.\n`,
);
console.log(
    "| switch off | by the count: right answers whose value it held alone, with others | run | by the arm: answers that turned | tokens in over the tasks | over the history turns |",
);
console.log("|---|---|---|---|---|---|");
for (const off of plan.arms) {
    const some = right.filter((cell) => (held.get(key(cell)) ?? []).some(off.closes));
    const alone = some.filter((cell) => (held.get(key(cell)) ?? []).every(off.closes));
    for (const run of [off.run, ...(off.second ? [off.second] : [])]) {
        if (!existsSync(join(dirOf(run), "scores.json"))) {
            console.log(
                `| ${off.name} | ${alone.length}, ${some.length - alone.length} | ${run} | no record | | |`,
            );
            continue;
        }
        const arm = armOf(run);
        const turned = right.filter(
            (cell) => !arm.find((other) => key(other) === key(cell))?.right,
        );
        const now = tokens(run);
        console.log(
            `| ${off.name} | ${alone.length}, ${some.length - alone.length} | ${run} | ${turned.length} | ${now.tasks} (${percent(now.tasks, base.tasks)}) | ${now.history} (${percent(now.history, base.history)}) |`,
        );
    }
}
