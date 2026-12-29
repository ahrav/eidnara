// Seat h264: bun reqcount.ts <cell>... counts, by phase, the requests to the scripted model that hold the silent word
// of each road, split into requests that carry the session's tools (the conversation) and the others (the harness's
// own small requests, as a title).
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { OUT } from "./lib.ts";
import { type Cell, ROADS, textsOf } from "./markers.ts";

for (const cell of process.argv.slice(2)) {
    const texts = textsOf(cell.replace(/(-(keep|search|stale))+$/, "") as Cell);
    const lines = readFileSync(join(OUT, cell, "requests.jsonl"), "utf8").split("\n").filter(Boolean);
    const phases = new Map<string, { all: number; main: number; hits: Map<string, number> }>();
    for (const line of lines) {
        const { phase, body } = JSON.parse(line) as { phase: string; body: { tools?: unknown[] } };
        const row = phases.get(phase) ?? { all: 0, main: 0, hits: new Map<string, number>() };
        row.all += 1;
        const main = Array.isArray(body.tools) && body.tools.length > 3;
        if (main) row.main += 1;
        if (main) for (const t of texts) if (line.includes(t.s)) row.hits.set(t.road, (row.hits.get(t.road) ?? 0) + 1);
        phases.set(phase, row);
    }
    console.log(`\n### ${cell}: requests that hold the silent word, by phase (conversation requests alone)\n`);
    console.log(`| phase | requests | conversation | ${ROADS.join(" | ")} |`);
    console.log(`|---|---|---|${ROADS.map(() => "---").join("|")}|`);
    for (const [phase, row] of phases) console.log(`| ${phase} | ${row.all} | ${row.main} | ${ROADS.map((road) => row.hits.get(road) ?? 0).join(" | ")} |`);
}
