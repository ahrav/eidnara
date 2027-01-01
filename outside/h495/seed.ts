// Seat h495's seeding: writes the corpus's memories into one workspace of one data root by the product's seeding mode,
// one statement a memory, in the corpus's order (as seat h451's seed.ts does).
// Run: bun seed.ts <data root> <workspace> <program> <out file> [<corpus directory>]
import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const [data, workspace, program, out, corpus = "corpus"] = process.argv.slice(2);
if (!data || !workspace || !program || !out) throw new Error("usage: bun seed.ts <data root> <workspace> <program> <out file> [<corpus directory>]");
const scratch = readFileSync("/home/tsw/research/outside/scratch-path", "utf8").trim();
const env = { PATH: "/usr/bin:/bin", HOME: `${scratch}/home`, XDG_CONFIG_HOME: `${scratch}/cfg`, XDG_DATA_HOME: data };
const memories: { name: string; summary: string; rationale: string }[] = JSON.parse(readFileSync(`/home/tsw/research/outside/${corpus}/memories.json`, "utf8"));
const seeded: { name: string; object_id: string; revision: number }[] = [];
const started = Date.now();
for (const memory of memories) {
    const statement = JSON.stringify({
        workspace,
        existing_project: false,
        write: { put: { name: memory.name, memory: { category: "DECISION", summary: memory.summary, rationale: memory.rationale, source_kind: "assistant", lineage: "eidnara_memory" } } },
    });
    let printed = "";
    for (let attempt = 0; attempt < 30; attempt++) {
        const ran = spawnSync(program, ["gateway", "--seed", statement], { env, encoding: "utf8" });
        printed = `${ran.stdout}${ran.stderr}`.trim();
        if (ran.status === 0) break;
        if (!printed.includes("store_starting")) throw new Error(`${memory.name}: exit ${ran.status}: ${printed}`);
        Bun.sleepSync(500);
    }
    const answer = JSON.parse(printed.split("\n")[0]);
    seeded.push({ name: memory.name, object_id: answer.object_id, revision: answer.revision });
}
writeFileSync(out, `${JSON.stringify(seeded, null, 1)}\n`);
console.log(`seeded ${seeded.length} memories into ${workspace} under ${data} in ${Date.now() - started} ms`);
