// Seat h237: the two tables from the asked rows of a fresh and an aged root.
//   bun table.ts <fresh root> <aged root> [label]
import { readFileSync } from "node:fs";
import { join } from "node:path";

type Class = "current" | "both" | "old" | "nothing";
interface Row {
    road: string;
    fact: number;
    kind: string;
    cls: Class;
    top?: Class;
    bytes: number;
    ms: number;
    olds: string[];
}
const [freshRoot, agedRoot, label = "tip"] = process.argv.slice(2);
const load = (root: string): Row[] => (JSON.parse(readFileSync(join(root, "out", `ask-${label}.json`), "utf8")) as { rows: Row[] }).rows;
const fresh = load(freshRoot as string);
const aged = load(agedRoot as string);
const median = (values: number[]): number => {
    const sorted = [...values].sort((a, b) => a - b);
    return sorted.length === 0 ? 0 : (sorted[Math.floor((sorted.length - 1) / 2)] as number);
};
const roads = [...new Set(aged.map((row) => row.road))];
const cell = (rows: Row[]): string => {
    const n = (cls: Class): number => rows.filter((row) => row.cls === cls).length;
    return `${n("current")} / ${n("both")} / ${n("old")} / ${n("nothing")} | ${median(rows.map((row) => row.bytes))} | ${median(rows.map((row) => row.ms))}`;
};
console.log(`Table 1 (${label}). Each cell: current alone / current beside old / old alone / nothing, of 40; then median bytes sent and median ms.\n`);
console.log("| road | fresh: counts | bytes | ms | aged: counts | bytes | ms |");
console.log("| --- | --- | --- | --- | --- | --- | --- |");
for (const road of roads) console.log(`| ${road} | ${cell(fresh.filter((row) => row.road === road))} | ${cell(aged.filter((row) => row.road === road))} |`);
console.log("\nThe first result alone, on the roads that rank (current / both / old / nothing):\n");
console.log("| road | fresh | aged |");
console.log("| --- | --- | --- |");
for (const road of roads) {
    const tops = (rows: Row[]): string => {
        const mine = rows.filter((row) => row.road === road && row.top !== undefined);
        const n = (cls: Class): number => mine.filter((row) => row.top === cls).length;
        return mine.length === 0 ? "" : `${n("current")} / ${n("both")} / ${n("old")} / ${n("nothing")}`;
    };
    if (tops(aged) !== "") console.log(`| ${road} | ${tops(fresh)} | ${tops(aged)} |`);
}
console.log("\nBy kind of fact (aged; current alone of the kind's count):\n");
const kinds = [...new Set(aged.map((row) => row.kind))];
console.log(`| road | ${kinds.join(" | ")} |`);
console.log(`| --- | ${kinds.map(() => "---").join(" | ")} |`);
for (const road of roads)
    console.log(
        `| ${road} | ${kinds
            .map((kind) => {
                const mine = aged.filter((row) => row.road === road && row.kind === kind);
                const was = fresh.filter((row) => row.road === road && row.kind === kind);
                return `${mine.filter((row) => row.cls === "current").length} of ${mine.length} (fresh ${was.filter((row) => row.cls === "current").length})`;
            })
            .join(" | ")} |`,
    );
// Table 2: the aged project's misses by cause, counted where the fresh project gave the current fact alone on the same road.
const causes = [
    "a replaced value of the chain is sent beside the current one",
    "a replaced value of the chain is sent and the current one is not (the chain read at the wrong end)",
    "a contradicting statement is sent beside the current one, behind it",
    "a contradicting statement is sent beside the current one and ranks first",
    "a contradicting statement is sent and the current one is not",
    "the current fact is not sent and nothing of it is",
] as const;
const causeOf = (row: Row): (typeof causes)[number] => {
    const chain = row.olds.includes("superseded");
    if (row.cls === "nothing") return causes[5];
    if (chain) return row.cls === "both" ? causes[0] : causes[1];
    if (row.cls === "old") return causes[4];
    return row.top !== undefined && row.top !== "current" && row.top !== "both" ? causes[3] : causes[2];
};
console.log(`\nTable 2 (${label}). The aged project's misses by cause, on questions that the fresh project answered with the current fact alone on the same road. In brackets: the misses that the fresh project has too.\n`);
console.log(`| road | misses | ${causes.join(" | ")} |`);
console.log(`| --- | --- | ${causes.map(() => "---").join(" | ")} |`);
for (const road of roads) {
    const misses = aged.filter((row) => row.road === road && row.cls !== "current");
    const freshOk = (row: Row): boolean => fresh.find((other) => other.road === road && other.fact === row.fact)?.cls === "current";
    const own = misses.filter(freshOk);
    const shared = misses.filter((row) => !freshOk(row));
    console.log(`| ${road} | ${own.length} (${shared.length}) | ${causes.map((cause) => `${own.filter((row) => causeOf(row) === cause).length} (${shared.filter((row) => causeOf(row) === cause).length})`).join(" | ")} |`);
}
console.log("\nWhere the older values that were sent came from (aged, count of question-road pairs that held one):\n");
const origins = ["superseded", "remark", "report", "agent_note"];
console.log(`| road | ${origins.join(" | ")} |`);
console.log(`| --- | ${origins.map(() => "---").join(" | ")} |`);
for (const road of roads) console.log(`| ${road} | ${origins.map((origin) => aged.filter((row) => row.road === road && row.olds.includes(origin)).length).join(" | ")} |`);
