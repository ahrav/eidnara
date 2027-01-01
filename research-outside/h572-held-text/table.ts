// Outside seat h572: the table of `cost.ts` runs, the tip's beside the prototype's, with the spread of each build's
// own runs. For each cell and figure it prints the least and the greatest of the runs' medians.
//
// usage: bun table.ts <tip run>... -- <prototype run>...
import { readFileSync } from "node:fs";

const args = process.argv.slice(2);
const split = args.indexOf("--");
const load = (paths: string[]) => paths.map((path) => JSON.parse(readFileSync(path, "utf8")));
const tip = load(args.slice(0, split));
const proto = load(args.slice(split + 1));
const figures = ["steady", "held", "neighbour", "moved", "refresh", "poll"];
const fmt = (value: number): string => (value >= 100 ? value.toFixed(0) : value >= 10 ? value.toFixed(1) : value.toFixed(2));

function range(runs: any[], size: string, n: number, figure: string): [number, number] {
    const medians = runs.map((run) => run.cells.find((cell: any) => cell.size === size && cell.n === n).ms[figure].median);
    return [Math.min(...medians), Math.max(...medians)];
}
const show = ([least, greatest]: [number, number]): string => `${fmt(least)} to ${fmt(greatest)}`;

console.log(`tip: ${tip.map((run) => run.build.sha256.slice(0, 12)).join(", ")}; prototype: ${proto.map((run) => run.build.sha256.slice(0, 12)).join(", ")}`);
console.log(`rounds a run: ${tip[0].rounds}; each entry: the least and the greatest of the runs' medians, in milliseconds`);
console.log("");
console.log(`| text | n | ${figures.map((figure) => `${figure}: tip | ${figure}: prototype`).join(" | ")} | poll bytes | moved answer bytes: tip | prototype |`);
console.log(`| --- | --- | ${figures.map(() => "--- | ---").join(" | ")} | --- | --- | --- |`);
let widest = 0;
for (const cell of tip[0].cells) {
    const { size, n } = cell;
    const row: string[] = [];
    for (const figure of figures) {
        for (const runs of [tip, proto]) {
            const [least, greatest] = range(runs, size, n, figure);
            widest = Math.max(widest, (greatest - least) / least);
            row.push(show([least, greatest]));
        }
    }
    const protoCell = proto[0].cells.find((it: any) => it.size === size && it.n === n);
    console.log(`| ${size} | ${n} | ${row.join(" | ")} | ${cell.bytes.poll.median} | ${cell.bytes.moved.median} | ${protoCell.bytes.moved.median} |`);
}
console.log("");
console.log(`the widest spread of one build's runs in any entry: ${(widest * 100).toFixed(0)} percent of the least`);
const told = (runs: any[]) => runs.map((run) => run.cells.map((cell: any) => `${cell.told}/${cell.toldOf}`).join(" ")).join(" ; ");
console.log(`told of the moved pair by the probe's answer (each cell, each run): tip ${told(tip)}`);
console.log(`prototype ${told(proto)}`);
console.log(`lines of the refresh a round: tip ${tip[0].cells[0].refreshLinesPerRound}, prototype ${proto[0].cells[0].refreshLinesPerRound}`);

// The spread of each build's own runs by text size, and a control run beside the tip's runs where one is named by
// `H572_CONTROL` (the prototype bound without `watch`).
for (const [name, runs] of [["tip", tip], ["prototype", proto]] as const) {
    for (const size of ["small", "large"]) {
        let spread = 0;
        let where = "";
        for (const cell of runs[0].cells.filter((it: any) => it.size === size)) {
            for (const figure of figures) {
                const [least, greatest] = range(runs, size, cell.n, figure);
                if ((greatest - least) / least > spread) {
                    spread = (greatest - least) / least;
                    where = `${figure} at n=${cell.n}`;
                }
            }
        }
        console.log(`widest spread of the ${name}'s runs, ${size} texts: ${(spread * 100).toFixed(0)} percent (${where})`);
    }
}
if (process.env.H572_CONTROL) {
    const control = JSON.parse(readFileSync(process.env.H572_CONTROL, "utf8"));
    console.log("");
    console.log(`control ${control.build.sha256.slice(0, 12)} bound without watch, one run, beside the tip's least and greatest:`);
    console.log(`| text | n | ${figures.map((figure) => `${figure}: control | tip`).join(" | ")} | told |`);
    console.log(`| --- | --- | ${figures.map(() => "--- | ---").join(" | ")} | --- |`);
    for (const cell of control.cells) {
        const row = figures.map((figure) => `${fmt(cell.ms[figure].median)} | ${show(range(tip, cell.size, cell.n, figure))}`);
        console.log(`| ${cell.size} | ${cell.n} | ${row.join(" | ")} | ${cell.told}/${cell.toldOf} |`);
    }
}
