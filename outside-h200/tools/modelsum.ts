// modelsum.ts LOG: by step (phase) and caller, how many requests the scripted model was sent and how many of them
// held at least one value of each class (R: K1 to K4, the keys the scanner takes; U: K5, N, H), with the cells held.
import { readFileSync } from "node:fs";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

const needles: Array<[string, string]> = [];
for (const harness of ["P", "O"] as const)
    for (let road = 1; road <= 7; road += 1) for (const kind of plan.VALUES) needles.push([`${kind}.${harness}${plan.ROADS[road - 1]}`, plan.needle(kind, harness, road)]);
const rows: Record<string, { n: number; r: number; u: number; cells: Set<string> }> = {};
for (const line of readFileSync(process.argv[2] as string, "utf8").split("\n")) {
    if (line.length === 0) continue;
    const entry = JSON.parse(line);
    const key = `${entry.phase} ${entry.peer}/${entry.caller}`;
    rows[key] ??= { n: 0, r: 0, u: 0, cells: new Set() };
    const row = rows[key] as { n: number; r: number; u: number; cells: Set<string> };
    row.n += 1;
    const body = String(entry.body).replaceAll("\\n", "\n");
    const held = needles.filter(([, text]) => body.includes(text)).map(([cell]) => cell);
    if (held.some((cell) => /^K[1-4]\./.test(cell))) row.r += 1;
    if (held.some((cell) => /^(K5|N|H)\./.test(cell))) row.u += 1;
    for (const cell of held) row.cells.add(cell);
}
for (const [key, row] of Object.entries(rows)) {
    const roads = (prefix: RegExp) => [...new Set([...row.cells].filter((cell) => prefix.test(cell)).map((cell) => cell.split(".")[1]))].sort().join(",");
    console.log(`${key}: ${row.n} requests; with a key of K1-K4: ${row.r} (${roads(/^K[1-4]\./)}); with K5, N or H: ${row.u} (${roads(/^(K5|N|H)\./)})`);
}
