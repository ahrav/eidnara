// The outside seat h419's figures of one capability off beside its control: right answers, the harness's calls and
// input tokens over the tasks, the searches, and the input tokens of the history turns, for each age.
//
//   bun outside/h419-system/delta.ts <directory of the runs> <plan>
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { PLANS, planOf } from "./attribute";
import { cellsOf } from "./table";

const [root = "", planName = ""] = process.argv.slice(2);
const plan = planOf(planName);
if (!plan) throw new Error(`usage: delta.ts <runs> <${Object.keys(PLANS).join(" | ")}>`);

function figures(run: string, age: string) {
    const dir = join(root, run);
    if (!existsSync(join(dir, "scores.json"))) return undefined;
    const rows = cellsOf(dir).filter((cell) => cell.means === "eidnara" && cell.age === age);
    const work: { age: string; means: string; workTurns: { estimatedInputTokens: number }[] }[] =
        JSON.parse(readFileSync(join(dir, "work.json"), "utf8"));
    const sum = (of: (cell: (typeof rows)[number]) => number) =>
        rows.reduce((total, cell) => total + of(cell), 0);
    return {
        right: rows.filter(({ right }) => right).length,
        tasks: rows.length,
        calls: sum((cell) => cell.harnessCalls),
        tokens: sum((cell) => cell.tokensIn),
        searches: sum((cell) => cell.searches),
        history: work
            .filter((report) => report.age === age && report.means === "eidnara")
            .flatMap(({ workTurns }) => workTurns)
            .reduce((total, { estimatedInputTokens }) => total + estimatedInputTokens, 0),
    };
}

const percent = (now: number, base: number) =>
    base === 0 ? "" : ` (${now >= base ? "+" : ""}${((100 * (now - base)) / base).toFixed(1)}%)`;
console.log(
    "| off | run | age | right | harness calls | tokens in, tasks | searches | tokens in, history turns |",
);
console.log("|---|---|---|---|---|---|---|---|");
for (const age of ["fresh", "aged"]) {
    const base = figures(plan.control, age);
    if (!base) continue;
    console.log(
        `| nothing (the control) | ${plan.control} | ${age} | ${base.right} of ${base.tasks} | ${base.calls} | ${base.tokens} | ${base.searches} | ${base.history} |`,
    );
    for (const off of plan.arms) {
        const now = figures(off.run, age);
        if (!now) {
            console.log(`| ${off.name} | ${off.run} | ${age} | no record | | | | |`);
            continue;
        }
        console.log(
            `| ${off.name} | ${off.run} | ${age} | ${now.right} of ${now.tasks} | ${now.calls} | ${now.tokens}${percent(now.tokens, base.tokens)} | ${now.searches} | ${now.history}${percent(now.history, base.history)} |`,
        );
    }
}
