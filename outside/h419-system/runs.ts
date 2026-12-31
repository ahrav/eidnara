// The outside seat h419's list of its runs, a row a run: the day, the harness, the scripted model, what was turned
// off, how the run ended and how long it lived, and for each means the right answers of the fresh and the aged project.
//
//   bun outside/h419-system/runs.ts <directory of the runs>
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { cellsOf } from "./table";

const [root = ""] = process.argv.slice(2);
console.log(
    "| run | day | harness | scripted model | off | seconds | end | right by means (fresh, aged) |",
);
console.log("|---|---|---|---|---|---|---|---|");
for (const name of readdirSync(root).sort()) {
    const dir = join(root, name);
    if (!existsSync(join(dir, "run.json"))) continue;
    const run = JSON.parse(readFileSync(join(dir, "run.json"), "utf8"));
    const day =
        run.day.world === undefined
            ? `the seat's, ${run.day.reads} reads`
            : `generated${run.day.tier && run.day.tier !== "xs" ? ` (tier ${run.day.tier})` : ""}, seed ${run.day.world}`;
    const member = (run.overlay as string)
        .replace(/[{}"]/g, "")
        .replace(/:false$/, "")
        .replaceAll(":", ".");
    const off = [
        member,
        ...(run.day.without?.length ? [`without ${run.day.without.join(",")}`] : []),
        ...(run.day.noWrite ? ["no write in the history"] : []),
        ...Object.keys(run.day.projectFiles ?? {}).map((path) => `the project's ${path}`),
    ]
        .filter(Boolean)
        .join("; ");
    const cells = cellsOf(dir);
    const means = [...new Set(cells.map((cell) => cell.means))];
    const right = means
        .map((kind) => {
            const of = (age: string) => {
                const rows = cells.filter((cell) => cell.means === kind && cell.age === age);
                return `${rows.filter((cell) => cell.right).length}/${rows.length}`;
            };
            return `${kind} ${of("fresh")}, ${of("aged")}`;
        })
        .join("; ");
    const end = run.failure
        ? String(run.failure)
              .replace(/^Error: the arm /, "")
              .replace(
                  /\{.*prompt is too long: (\d+) tokens > (\d+) maximum.*$/,
                  "ContextOverflowError, $1 tokens > $2",
              )
              .slice(0, 110)
        : "records";
    console.log(
        `| ${name} | ${day} | ${run.day.harness} | ${run.means.some((kind: string) => kind.startsWith("eidnara")) ? (run.policy === "earn" ? "searching" : "default branch's") : "-"} | ${off || "-"} | ${Math.round(run.lived_ms / 1000)} | ${end} | ${right || "-"} |`,
    );
}
