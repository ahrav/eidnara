#!/usr/bin/env bun
/**
 * Outside seat h346: reads the request bodies that a driver of this directory kept beside its rows and writes the
 * rows' last column anew, with the places as `places.ts` tells them now.
 *
 *     bun packages/e2e-tests/outside-h346/recount.ts <rows.tsv>...
 */
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { placesOf, tally } from "./places";

const SERVER = { zorvex11: "read", quillon22: "note", brimtal33: "task", fennick44: "typed", dravone55: "tail", hallux66: "inside", ostrand77: "said" };
const PROJECT = { zorvex11: "block", quillon22: "search", brimtal33: "note", dravone55: "said" };
const PI_SERVER = { zorvex11: "read", quillon22: "tail", brimtal33: "note", dravone55: "said" };

for (const file of process.argv.slice(2)) {
    const run = basename(file, ".rows.tsv");
    const names: Record<string, string> = run.startsWith("oc-") ? SERVER : run.includes("mcp-") ? PI_SERVER : PROJECT;
    const bodies = file.replace(/\.rows\.tsv$/, ".bodies");
    const kept = readdirSync(bodies).sort();
    const [head, ...lines] = readFileSync(file, "utf8").trimEnd().split("\n");
    if (kept.length !== lines.length) throw new Error(`${run}: ${kept.length} bodies for ${lines.length} rows`);
    let changed = 0;
    const next = lines.map((line, at) => {
        const cells = line.split("\t");
        const body = JSON.parse(readFileSync(join(bodies, kept[at] as string), "utf8"));
        const words = tally(placesOf(body, Object.keys(names)), names);
        const before = cells.pop();
        if ((before ?? "").split(" ").sort().join(" ") !== words.split(" ").sort().join(" ")) changed += 1;
        return [...cells, words].join("\t");
    });
    writeFileSync(file, `${head}\n${next.join("\n")}\n`);
    console.log(`${run}: ${lines.length} rows, ${changed} with another last column`);
}
