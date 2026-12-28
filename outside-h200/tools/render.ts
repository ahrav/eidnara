// render.ts STAGE...: one table from the scans of one data root. Rows: value class by harness by road; columns:
// places; each cell: the count at each stage, in the order given, joined by "/". Cells of one class that differ
// from each other are listed below the table.
import { readFileSync } from "node:fs";

const S = "/data/tsw/tmp/h200.zrbA2t";
const stages = process.argv.slice(2);
const scans = stages.map((stage) => JSON.parse(readFileSync(`${S}/scans/${stage}.json`, "utf8")));

type Place = { name: string; kind: "live" | "raw" | "git"; test: (where: string) => boolean };
const logs = (where: string) => /(\.log(\.1)?$)/.test(where);
const PLACES: Place[] = [
    { name: "kernel store, live rows (the memory)", kind: "live", test: (w) => w.includes("kernel.sqlite:") },
    { name: "kernel store file and its log, raw", kind: "raw", test: (w) => /kernel\.sqlite(-wal)?$/.test(w) },
    { name: "`store.db` `tags` (a session's stored messages), live", kind: "live", test: (w) => w.includes("store.db:tags.") },
    { name: "`store.db` `cache_state` (prompt text shown), live", kind: "live", test: (w) => w.includes("store.db:cache_state.") },
    { name: "`store.db` `history_segments` (summaries), live", kind: "live", test: (w) => w.includes("store.db:history_segments.") },
    { name: "`store.db` other tables (queue, notes, to-do, ...), live", kind: "live", test: (w) => w.includes("store.db:") && !/store\.db:(tags|cache_state|history_segments)\./.test(w) },
    { name: "`store.db` file and its log, raw", kind: "raw", test: (w) => /store\.db(-wal)?$/.test(w) },
    { name: "OpenCode's `opencode.db`, live rows", kind: "live", test: (w) => w.includes("opencode.db:") },
    { name: "`opencode.db` file and its log, raw", kind: "raw", test: (w) => /opencode\.db(-wal)?$/.test(w) },
    { name: "Pi's session file, raw", kind: "raw", test: (w) => /\.pi\/agent\/sessions\//.test(w) },
    { name: "logs (daemon, plugins, OpenCode), raw", kind: "raw", test: logs },
    { name: "other files (temporary directory, config), raw", kind: "raw", test: (w) => !/kernel\.sqlite|store\.db|opencode\.db|\.pi\/agent\/sessions\//.test(w) && !logs(w) },
    { name: "OpenCode's snapshot of the project's files (Git objects)", kind: "git", test: () => true },
];

function counts(cell: string): string[] {
    return PLACES.map((place) =>
        scans
            .map((scan) => {
                const found = (scan[place.kind] ?? {})[cell] ?? {};
                let n = 0;
                for (const [where, count] of Object.entries(found)) if (place.test(where)) n += count as number;
                return String(n);
            })
            .join("/"),
    );
}

const ROAD = ["A typed message", "B typed rule", "C file read", "D tool output", "E correction", "F agent note", "G to-do entry", "L pasted log over 16 KiB", "M agent memory tool"];
const ROADS = (process.env.H200_ROADS ?? "1,2,3,4,5").split(",").map(Number);
const CLASSES: Array<[string, string[]]> = [
    ["K1-K4", ["K1", "K2", "K3", "K4"]],
    ["K5, N, H", ["K5", "N", "H"]],
];
const zero = stages.map(() => "0").join("/");
const table: Array<[string, string, string, string[]]> = [];
const odd: string[] = [];
for (const [label, kinds] of CLASSES)
    for (const harness of ["P", "O"])
        for (const road of ROADS) {
            const rows = kinds.map((kind) => counts(`${kind}.${harness}${road}`));
            const first = rows[0] as string[];
            table.push([label, harness === "P" ? "Pi" : "OpenCode", ROAD[road - 1] as string, first]);
            rows.forEach((row, at) => {
                row.forEach((value, column) => {
                    if (value !== first[column]) odd.push(`${kinds[at]} ${harness === "P" ? "Pi" : "OpenCode"} road ${"ABCDEFGLM"[road - 1]}, P${column + 1}: ${value} (the row shows ${kinds[0]}: ${first[column]})`);
                });
            });
        }
const keep = PLACES.map((_, column) => table.some((row) => row[3][column] !== zero) || odd.some((line) => line.includes(`, P${column + 1}:`)));
console.log(`Stages, in each cell in this order: ${stages.join(" / ")}.\n`);
console.log(`| values | harness | road | ${PLACES.map((_, at) => `P${at + 1}`).filter((_, at) => keep[at]).join(" | ")} |`);
console.log(`|---|---|---|${PLACES.filter((_, at) => keep[at]).map(() => "---").join("|")}|`);
for (const [label, harness, road, row] of table) console.log(`| ${label} | ${harness} | ${road} | ${row.filter((_, at) => keep[at]).join(" | ")} |`);
console.log(`\nPlaces: ${PLACES.map((place, at) => `P${at + 1} ${place.name}`).join("; ")}.`);
console.log(`\nPlaces with 0 in every cell at every stage, left out of the table: ${PLACES.map((_, at) => `P${at + 1}`).filter((_, at) => !keep[at]).join(", ") || "none"}.`);
console.log(`\nCells whose count differs from the row\u0027s first value (${odd.length}):`);
for (const line of odd) console.log(`- ${line}`);
