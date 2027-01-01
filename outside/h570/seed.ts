// Seat h570's seeding: writes the corpus's memories into the one workspace of the seat's data root by the product's
// seeding mode, one statement a memory, in the corpus's order (as the seed.ts of seats h451 and h495 does).
// Run: bun seed.ts <program> <out file>
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { ENV, WORKSPACE, memories } from "./lib";

const [program, out] = process.argv.slice(2);
if (!program || !out) throw new Error("usage: bun seed.ts <program> <out file>");
const seeded: { name: string; object_id: string; revision: number }[] = [];
const started = Date.now();
for (const memory of memories) {
    const statement = JSON.stringify({
        workspace: WORKSPACE,
        existing_project: false,
        write: { put: { name: memory.name, memory: { category: "DECISION", summary: memory.summary, rationale: memory.rationale, source_kind: "assistant", lineage: "eidnara_memory" } } },
    });
    let printed = "";
    for (let attempt = 0; attempt < 30; attempt++) {
        const ran = spawnSync(program, ["gateway", "--seed", statement], { env: ENV, encoding: "utf8" });
        printed = `${ran.stdout}${ran.stderr}`.trim();
        if (ran.status === 0) break;
        if (!printed.includes("store_starting")) throw new Error(`${memory.name}: exit ${ran.status}: ${printed}`);
        Bun.sleepSync(500);
    }
    const answer = JSON.parse(printed.split("\n")[0]);
    seeded.push({ name: memory.name, object_id: answer.object_id, revision: answer.revision });
}
writeFileSync(out, `${JSON.stringify(seeded, null, 1)}\n`);
console.log(`seeded ${seeded.length} memories into ${WORKSPACE} in ${Date.now() - started} ms`);
