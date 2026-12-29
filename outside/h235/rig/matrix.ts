// Seat h235: the scan of one cell as a table of word by place: bun matrix.ts <title> < scan output
import { readFileSync } from "node:fs";
const title = process.argv[2] ?? "";
const CLASSES: Array<[RegExp, string]> = [
    [/store\.db \[table tags\.source_bytes\]/, "history rows"],
    [/store\.db \[table history_segments\./, "summaries"],
    [/store\.db \[table (notes|changefeed)\./, "notes"],
    [/store\.db \[table cache_state\./, "cache state"],
    [/store\.db \[table /, "other tables"],
    [/kernel\.sqlite \[table decisions\./, "memories"],
    [/kernel\.sqlite \[table /, "kernel, other"],
    [/artifacts\/objects\//, "captured sources"],
    [/\.eidnara-coordination\//, "daemon log"],
    [/^t\//, "plugin log, temp"],
];
const WORDS = ["vexorquintshort", "vexorquinthead", "vexorquintlarge", "vexorquintmiddle", "vexorquinttail", "vexorquintfail", "vexorquintthrow", "vexorquintreadshort", "vexorquintrestart", "vexorquintfork", "vexorquintsub", "vexorquintmodel", "vexorquintperson", "vexorquintnote", "vexorquintmemo", "vexorquintsubq", "zimbrakontrol", "DIGEST", "LENGTH"];
const columns = [...new Set(CLASSES.map(([, name]) => name))];
const table = new Map<string, Map<string, number>>();
for (const line of readFileSync(0, "utf8").split("\n")) {
    const [place, hits] = line.split("\t");
    if (!place || !hits || /\[raw bytes of the file\]|model\.onnx/.test(place)) continue;
    const column = CLASSES.find(([pattern]) => pattern.test(place))?.[1] ?? "elsewhere";
    for (const hit of hits.split(" ")) {
        const at = hit.lastIndexOf("=");
        const what = hit.slice(0, at);
        const word = /^(DIGEST|LENGTH)/.exec(what)?.[1] ?? what;
        const row = table.get(word) ?? new Map<string, number>();
        row.set(column, (row.get(column) ?? 0) + Number(hit.slice(at + 1)));
        table.set(word, row);
    }
}
if (!columns.includes("elsewhere")) columns.push("elsewhere");
console.log(`| ${title} | ${columns.join(" | ")} |`);
console.log(`|---|${columns.map(() => "---").join("|")}|`);
for (const word of WORDS) console.log(`| ${word} | ${columns.map((c) => table.get(word)?.get(c) ?? "-").join(" | ")} |`);
