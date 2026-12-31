// Outside seat h478: whether the prototype changes a byte of an answer to a request that names no state. On a seeded
// root whose daemon runs, one binding sends a fixed list of Finds and Reads under fixed request ids and prints the
// SHA-256 of the answers' lines; the same root is then served by the other build and the two digests compared.
//
//   H478_SCRATCH=<scratch> bun bytes.ts <root name> <out.json>
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { bound, SCRATCH } from "./rig";

const [name, out] = process.argv.slice(2);
const host = await bound(join(SCRATCH, name), "ws-cost", "p-1");
const lines: string[] = [];
let held: { key: string; revision: number }[] = [];
for (const [query, limit] of [
    ["harbor", 1],
    ["harbor", 10],
    ["harbor", 32],
    ["lighthouse", 1],
    ["lighthouse", 32],
    ["team keeps", 5],
    ["", 5],
    ["no-such-word-anywhere", 5],
] as const) {
    const found = await host.find(query, limit);
    lines.push(found.line);
    if (query === "harbor" && limit === 32) held = found.answer.results;
}
for (const pair of held.slice(0, 10)) lines.push((await host.read(pair.key, pair.revision)).line);
lines.push((await host.read(held[0].key, held[0].revision + 1)).line);
lines.push((await host.read("mem_00000000000000000000000000000000", 1)).line);
await host.close();
const digest = createHash("sha256").update(lines.join("\n")).digest("hex");
console.log(`${name}: ${lines.length} answer lines, ${Buffer.byteLength(lines.join("\n"))} bytes, sha256 ${digest}`);
writeFileSync(out, JSON.stringify({ root: name, lines: lines.length, sha256: digest, answers: lines }, null, 1) + "\n");
