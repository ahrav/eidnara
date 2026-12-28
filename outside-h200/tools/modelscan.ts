// modelscan.ts LOG [PHASE_REGEX]: of the requests the scripted model was sent (each logged whole by peer.ts), how many
// held each cell's value, by the caller that sent it. With `--list`, one line a request.
import { readFileSync } from "node:fs";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

const log = process.argv[2] as string;
const phase = new RegExp(process.argv[3] ?? ".");
const list = process.argv.includes("--list");
const needles: Array<[string, string]> = [];
for (const harness of ["P", "O"] as const)
    for (let road = 1; road <= 5; road += 1) for (const kind of plan.VALUES) needles.push([`${kind}.${harness}${road}`, plan.needle(kind, harness, road)]);
const counts: Record<string, Record<string, number>> = {};
let total = 0;
const callers: Record<string, number> = {};
for (const line of readFileSync(log, "utf8").split("\n")) {
    if (line.length === 0) continue;
    const entry = JSON.parse(line);
    if (!phase.test(entry.phase)) continue;
    total += 1;
    const who = `${entry.peer}/${entry.caller}`;
    callers[who] = (callers[who] ?? 0) + 1;
    const body = String(entry.body).replaceAll("\\n", "\n");
    const held: string[] = [];
    for (const [cell, text] of needles) {
        if (!body.includes(text)) continue;
        held.push(cell);
        counts[cell] ??= {};
        (counts[cell] as Record<string, number>)[who] = ((counts[cell] as Record<string, number>)[who] ?? 0) + 1;
    }
    if (list) console.log(`${entry.seq} ${entry.t.slice(11, 19)} ${entry.phase} ${who} ${entry.status} bytes=${entry.body.length} redacted-marks=${(body.match(/REDACTED/g) ?? []).length} held=${held.length} ${held.slice(0, 12).join(",")} ${String(entry.said).slice(0, 60)}`);
}
console.log(`requests: ${total} ${JSON.stringify(callers)}`);
for (const [cell] of needles) console.log(cell, counts[cell] ? Object.entries(counts[cell] as Record<string, number>).map(([who, n]) => `${who}=${n}`).join("  ") : "-");
