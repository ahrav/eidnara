// Seat h264: bun compact.ts <harness: oc|pi> prints one table a snapshot: road by place, each field the count of the
// silent word (the word no step asks the model to repeat) as `off / on / keep` for the three cells of the harness;
// D and L mark a place that holds the text's SHA-256 and its byte count.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { OUT } from "./lib.ts";
import { ROADS } from "./markers.ts";

const harness = process.argv[2] ?? "oc";
const cells = [`${harness}-off`, `${harness}-on`, `${harness}-on-keep`];
const GROUPS: Array<[string, RegExp]> = [
    ["store.db cache_state (the stored first message)", /store\.db \[table cache_state\./],
    ["store.db history_segments (summaries)", /store\.db \[table history_segments\.content/],
    ["store.db tags.source_bytes (stored history)", /store\.db \[table tags\./],
    ["kernel artifacts/objects (exact bytes)", /kernel\/artifacts\/objects\//],
    ["kernel.sqlite evidence_meta (digest, length)", /kernel\.sqlite \[table evidence_meta\./],
    ["daemon log, plugin log", /direct-host\.log|eidnara-e2e\.log/],
    ["the harness's own store", /opencode\.db \[table part\.data|\.pi\/agent\/sessions\//],
];
for (const snap of ["snap1", "snap2", "snap3"]) {
    const scans = cells.map((cell) => {
        const file = join(OUT, cell, `scan-${snap}.json`);
        return existsSync(file) ? (JSON.parse(readFileSync(file, "utf8")) as { places: Record<string, Record<string, number>> }) : null;
    });
    if (scans.every((scan) => scan === null)) continue;
    console.log(`\n### ${harness} ${snap} (${cells.join(" / ")})\n`);
    console.log(`| road | ${GROUPS.map(([g]) => g).join(" | ")} |`);
    console.log(`|---|${GROUPS.map(() => "---").join("|")}|`);
    for (const road of ROADS) {
        const fields = GROUPS.map(([, pattern]) =>
            scans
                .map((scan) => {
                    if (!scan) return "-";
                    let s = 0;
                    let d = 0;
                    let l = 0;
                    for (const [place, whats] of Object.entries(scan.places)) {
                        if (!pattern.test(place)) continue;
                        s += whats[`${road}.s`] ?? 0;
                        for (const [what, n] of Object.entries(whats)) {
                            if (what.startsWith(`${road} SHA-256`)) d += n;
                            if (what.startsWith(`${road} byte count`)) l += n;
                        }
                    }
                    return `${s}${d ? "D" : ""}${l ? "L" : ""}`;
                })
                .join(" / "),
        );
        console.log(`| ${road} | ${fields.join(" | ")} |`);
    }
}
