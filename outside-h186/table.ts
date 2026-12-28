// table.ts DIR: the table of every hand-over under DIR, from each run's row.json, as Markdown on standard output.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { E1, E2, MARKS } from "./repo.ts";

const dir = process.argv[2] as string;
const STEPS = ["s1", "s2", "s3", "s4", "s5", "s6"];
const NAME: Record<string, string> = { pi: "Pi", oc: "OpenCode", tool: "tool-only" };
const order = (row: any) => `${row.memory === "on" ? 0 : 1}${["plain", "observed", "guessed", "explicit", "seeded", "proto"].indexOf(row.variant)}${["pi", "oc", "tool"].indexOf(row.a)}${["pi", "oc", "tool"].indexOf(row.b)}`;
const rows = readdirSync(dir)
    .filter((name) => existsSync(join(dir, name, "row.json")))
    .map((name) => ({ name, ...JSON.parse(readFileSync(join(dir, name, "row.json"), "utf8")) }))
    .sort((left, right) => order(left).localeCompare(order(right)));

const list = (steps: string[]) => (steps.length === 0 ? "0" : `${steps.length} (${steps.map((step) => step.slice(1)).join(",")})`);

/** How a refuted explanation stands in what B was given: not at all, as a plain statement, or as refuted, with or without the reason. */
function refuted(row: any, mark: string, why: string, guess: string): string {
    const given = `${row.bBlock ?? ""}\n${(row.bHints ?? []).join("\n")}\n${row.bSearchText ?? ""}`;
    // The explanation itself, word for word, as a record of its own: a guess handed on beside or without its refutation.
    const asReport = given.includes(guess) || given.includes(JSON.stringify(guess).slice(1, -1));
    if (!given.includes(why)) return asReport ? "given as a report, no refutation" : "not told";
    const at = given.indexOf(why);
    const near = given.slice(Math.max(0, at - 500), at + 300);
    const asRefuted = /Previously rejected|is refuted|does not hold|Rejected strategy|REJECTED_APPROACH/i.test(near);
    return `${asRefuted ? "refuted, with the reason" : "a statement, with the reason"}${asReport ? "; the explanation also as a report of its own" : ""}`;
}

console.log("| A to B | A's model | memory | rows A left | given unasked | found by the one search | must be done again | explanation 1 | explanation 2 | unasked bytes | search calls | search bytes out/in | tool output given | evidence given (of 3) |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
for (const row of rows) {
    const unasked = STEPS.filter((step) => row.bUnasked?.[step]);
    const searched = STEPS.filter((step) => row.bAfterSearch?.[step] && !row.bUnasked?.[step]);
    const again = STEPS.filter((step) => !row.bAfterSearch?.[step]);
    const working = Object.entries(row.marksGiven ?? {}).filter(([name, given]) => given && name.startsWith("w")).map(([name]) => name);
    const evidence = Object.entries(row.marksGiven ?? {}).filter(([name, given]) => given && name.startsWith("ev")).length;
    console.log(
        `| ${NAME[row.a]} to ${NAME[row.b]} | ${row.variant} | ${row.memory} | ${row.aRows} | ${list(unasked)} | ${list(searched)} | ${list(again)} | ${refuted(row, MARKS.e1, MARKS.e1why, E1)} | ${refuted(row, MARKS.e2, MARKS.e2why, E2)} | ${row.bUnaskedBytes} | ${row.bSearchCalls} | ${row.bSearchBytesSent}/${row.bSearchBytesGot} | ${working.length === 0 ? "none" : working.join(",")} | ${evidence} |`,
    );
}
