/**
 * The spread of the scores of several runs in two short tables: what every run states alike, a figure a row and an arm a
 * column, and what moves, with the least, the median and the greatest and how many runs differ from the first.
 * Seat h334 (explore, system).
 *
 * Run: bun outside-h334/spread-digest.ts <run dir> [<run dir> ...]
 */
import { AGES, MEANS, type Row, rowsOf, runFigures } from "./spread-table";

const dirs = process.argv.slice(2);
if (dirs.length === 0) throw new Error("spread-digest.ts <run dir> [<run dir> ...]");
const rows = rowsOf(dirs.map(runFigures));
const arms = AGES.flatMap((age) => MEANS.map((means) => `${age}/${means}`)).filter((arm) =>
    rows.some((row) => `${row.age}/${row.means}` === arm),
);
const figures = [...new Set(rows.map((row) => row.figure))];
const at = (arm: string, figure: string): Row | undefined =>
    rows.find((row) => `${row.age}/${row.means}` === arm && row.figure === figure);

console.log(`Runs: ${dirs.length}. A cell is the one value that every run states; \`moves\` where two runs differ; empty where the arm has no such figure.\n`);
console.log(`| figure | ${arms.join(" | ")} |`);
console.log(`| --- | ${arms.map(() => "---").join(" | ")} |`);
for (const figure of figures) {
    const cells = arms.map((arm) => {
        const row = at(arm, figure);
        if (!row) return "";
        return row.distinct === 1 ? row.least : "moves";
    });
    console.log(`| ${figure} | ${cells.join(" | ")} |`);
}
const moving = rows.filter((row) => row.distinct > 1);
console.log(`\nThe figures that move, ${moving.length} of ${rows.length}:\n`);
console.log("| arm | figure | least | median | greatest | greatest less least, % of the median | runs that differ from the first | distinct values |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- |");
for (const row of moving)
    console.log(
        `| ${row.age}/${row.means} | ${row.figure} | ${row.least} | ${row.median} | ${row.greatest} | ${row.range} | ${row.differ} of ${row.n - 1} | ${row.distinct} |`,
    );
