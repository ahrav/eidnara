/**
 * Lays several series of runs of one comparison side by side: for each figure of each arm that is not the same value in
 * every run of every series, the median of each series with its least and its greatest. Seat h334 (explore, system).
 *
 * Run: bun outside-h334/spread-across.ts <name>=<run dir>,<run dir>,... [<name>=...]
 */
import { AGES, type Figures, MEANS, median, runFigures } from "./spread-table";

const groups = process.argv.slice(2).map((arg) => {
    const at = arg.indexOf("=");
    return { name: arg.slice(0, at), runs: arg.slice(at + 1).split(",").filter(Boolean).map(runFigures) };
});
if (groups.length === 0) throw new Error("spread-across.ts <name>=<run dir>,... [<name>=...]");

const cell = (values: (number | string)[]): string => {
    if (values.length === 0) return "";
    if (values.every((value) => typeof value === "number")) {
        const numbers = values as number[];
        const [least, greatest] = [Math.min(...numbers), Math.max(...numbers)];
        return least === greatest ? String(least) : `${median(numbers)} (${least} to ${greatest})`;
    }
    const distinct = [...new Set(values.map(String))].sort();
    return distinct.join(" or ");
};

console.log(`Series: ${groups.map(({ name, runs }) => `${name}, ${runs.length} runs`).join("; ")}. A cell is the one value of a series, or its median with the least and the greatest.\n`);
console.log(`| arm | figure | ${groups.map(({ name }) => name).join(" | ")} |`);
console.log(`| --- | --- | ${groups.map(() => "---").join(" | ")} |`);
let [same, all] = [0, 0];
for (const age of AGES)
    for (const means of MEANS) {
        const arm = `${age}/${means}`;
        const first = groups.flatMap(({ runs }) => runs.map((run) => run.get(arm)))
            .find((figures): figures is Figures => figures !== undefined);
        if (!first) continue;
        for (const figure of Object.keys(first)) {
            const values = groups.map(({ runs }) => runs.flatMap((run) => run.get(arm)?.[figure] ?? []));
            all++;
            if (new Set(values.flat()).size === 1) {
                same++;
                continue;
            }
            console.log(`| ${arm} | ${figure} | ${values.map(cell).join(" | ")} |`);
        }
    }
console.log(`\n${same} of ${all} figures state one value in every run of every series and are left out.`);
