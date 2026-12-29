// Seat h241: the letters of cells.ts as one Markdown table, change by road. Usage: bun matrix.ts CELLS.json [OTHER.json].
// With a second file, a cell that differs shows both letters, as `w→W`.
import { readFileSync } from "node:fs";
type Table = Record<string, Record<string, string>>;
const read = (path: string): Table => JSON.parse(readFileSync(path, "utf8")) as Table;
const before = read(process.argv[2] as string);
const after = process.argv[3] ? read(process.argv[3]) : undefined;
const ROADS: [string, string][] = [
    ["gateway v1, Read with the revision found", "A"],
    ["gateway v1, Read with revision 0", "B"],
    ["gateway v2, Read with the revision found", "C"],
    ["tool mode, memory_read with the revision found", "D"],
    ["crate client: the text it holds beside the result found, no new Find", "P"],
    ["crate client: a new Find, then the text it holds beside that result", "Q"],
    ["Pi: search, then get by the id found", "E"],
    ["OpenCode: search, then get by the id found", "F"],
    ["Pi: the block of the session's start, at its later requests", "G"],
    ["OpenCode: the block of the session's start, at its later requests", "H"],
    ["Pi: a note that cites the rule, read back", "I"],
    ["OpenCode: the search's earlier answer in the conversation, no tool asked", "J"],
    ["Pi: a fold's summary that states the rule", "K"],
    ["OpenCode: a fold's summary that states the rule", "L"],
];
const letter = (table: Table | undefined, row: string, road: string): string => table?.[row]?.[road]?.[0] ?? " ";
console.log(`| change | ${ROADS.map(([, short]) => short).join(" | ")} |`);
console.log(`| --- | ${ROADS.map(() => "---").join(" | ")} |`);
for (const row of Object.keys(before)) {
    const cells = ROADS.map(([road]) => {
        const a = letter(before, row, road);
        const b = after ? letter(after, row, road) : a;
        return a === b ? a : `${a}→${b}`;
    });
    console.log(`| ${row} | ${cells.join(" | ")} |`);
}
const all = (table: Table): string[] => Object.values(table).flatMap((row) => Object.values(row).map((words) => words[0] as string));
const tally = (table: Table): string => {
    const letters = all(table);
    return ["N", "G", "W", "w", "O", "-", "E", "=", "·"].map((l) => `${l} ${letters.filter((x) => x === l).length}`).join(", ") + `; ${letters.length} cells`;
};
console.log(`\nbefore: ${tally(before)}`);
if (after) console.log(`behind: ${tally(after)}`);
