// Seat h264's table: bun report.ts <cell>... prints, for each cell and snapshot, road by place with the count of
// the silent word (s), of the quoted word (q), of the text's SHA-256 (D) and of its byte count (L).
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { OUT } from "./lib.ts";
import { ROADS } from "./markers.ts";

const GROUPS: Array<[string, RegExp]> = [
    ["m0 row", /store\.db \[table cache_state\./],
    ["summary", /store\.db \[table history_segments\./],
    ["history", /store\.db \[table tags\./],
    ["store other", /store\.db \[table /],
    ["store raw", /store\.db(-wal)? \[raw/],
    ["kernel bytes", /kernel\/artifacts\/objects\//],
    ["kernel rows", /kernel\.sqlite \[table /],
    ["kernel raw", /kernel\.sqlite(-wal)? \[raw/],
    ["daemon log", /direct-host\.log/],
    ["plugin log", /eidnara-e2e\.log|eidnara\.log/],
    ["harness store", /opencode\.db \[table |\.pi\/agent\/sessions\//],
    ["harness raw", /opencode\.db(-wal)? \[raw/],
    ["harness other", /opencode\/|\.pi\//],
    ["elsewhere", /./],
];
const groupOf = (place: string): string => (GROUPS.find(([, pattern]) => pattern.test(place)) as [string, RegExp])[0];

for (const cell of process.argv.slice(2)) {
    for (const snap of ["snap1", "snap2", "snap3"]) {
        const file = join(OUT, cell, `scan-${snap}.json`);
        if (!existsSync(file)) continue;
        const scan = JSON.parse(readFileSync(file, "utf8")) as { files: number; tables: number; cells: number; places: Record<string, Record<string, number>> };
        const table = new Map<string, Map<string, Record<string, number>>>();
        for (const [place, whats] of Object.entries(scan.places)) {
            const group = groupOf(place);
            for (const [what, n] of Object.entries(whats)) {
                const road = ROADS.find((r) => what.startsWith(r));
                if (!road) continue;
                const rest = what.slice(road.length);
                const kind = rest === ".s" ? "s" : rest === ".q" ? "q" : rest === ".k" ? "k" : /SHA-256/.test(rest) ? "D" : /byte count/.test(rest) ? "L" : /piece/.test(rest) ? "p" : "x";
                const row = table.get(road) ?? new Map<string, Record<string, number>>();
                const cellCounts = row.get(group) ?? {};
                cellCounts[kind] = (cellCounts[kind] ?? 0) + n;
                row.set(group, cellCounts);
                table.set(road, row);
            }
        }
        const used = GROUPS.map(([g]) => g).filter((g) => [...table.values()].some((row) => row.has(g)));
        console.log(`\n### ${cell} ${snap}: ${scan.files} files, ${scan.tables} tables, ${scan.cells} values\n`);
        console.log(`| road | ${used.join(" | ")} |`);
        console.log(`|---|${used.map(() => "---").join("|")}|`);
        for (const road of ROADS) {
            const row = table.get(road);
            const show = (group: string): string => {
                const c = row?.get(group);
                if (!c) return "0";
                return ["s", "q", "D", "L", "p", "x"].filter((k) => c[k]).map((k) => `${k}${c[k]}`).join(" ") || "0";
            };
            console.log(`| ${road} | ${used.map(show).join(" | ")} |`);
        }
    }
}
