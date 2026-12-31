// The outside seat h419's sums of its runs: for each arm, how many tasks it answered right, the harness's calls and
// input tokens over the tasks (the driver's estimate from the requests' bytes), the searches, and for an arm with
// Eidnara how many right answers each carrier held alone among the carriers of the task's last request.
//
//   bun outside/h419-system/sums.ts <run directory> [<run directory> ...]
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { cellsOf } from "./table";

console.log(
    "| run | harness | age | means | right | harness calls | tokens in, tasks | searches | tokens in, history turns | right answers by sole carrier |",
);
console.log("|---|---|---|---|---|---|---|---|---|---|");
for (const dir of process.argv.slice(2)) {
    const cells = cellsOf(dir);
    const work: { age: string; means: string; workTurns: { estimatedInputTokens: number }[] }[] =
        existsSync(join(dir, "work.json"))
            ? JSON.parse(readFileSync(join(dir, "work.json"), "utf8"))
            : [];
    const arms = [...new Set(cells.map(({ age, means }) => `${age} ${means}`))];
    for (const arm of arms) {
        const rows = cells.filter(({ age, means }) => `${age} ${means}` === arm);
        const [first] = rows;
        if (!first) continue;
        const sum = (of: (cell: (typeof rows)[number]) => number) =>
            rows.reduce((total, cell) => total + of(cell), 0);
        const sole = new Map<string, number>();
        for (const { right, holders } of rows) {
            if (!right || !holders || holders.length === 0) continue;
            const name = holders.filter((carrier) => carrier !== "system").join(" + ");
            sole.set(name, (sole.get(name) ?? 0) + 1);
        }
        const history = work
            .filter((report) => `${report.age} ${report.means}` === arm)
            .flatMap(({ workTurns }) => workTurns)
            .reduce((total, { estimatedInputTokens }) => total + estimatedInputTokens, 0);
        const carriers =
            first.holders === null
                ? ""
                : [...sole].map(([name, count]) => `${name}: ${count}`).join("; ");
        console.log(
            `| ${first.run} | ${first.harness} | ${first.age} | ${first.means} | ${rows.filter(({ right }) => right).length} of ${rows.length} | ${sum((cell) => cell.harnessCalls)} | ${sum((cell) => cell.tokensIn)} | ${sum((cell) => cell.searches)} | ${history} | ${carriers} |`,
        );
    }
}
