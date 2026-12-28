// ids.ts KERNEL.sqlite: for each cell whose value a stored memory holds, the memory's object id (mem_...), read
// from a snapshot of the kernel store. One line a memory: cell, object id.
import { Database } from "bun:sqlite";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";
const db = new Database(process.argv[2] as string, { readonly: true });
for (const harness of ["P", "O"] as const)
    for (const road of [2, 5, 9])
        for (const kind of plan.VALUES) {
            const rows = db.query("select object_id from decisions where object_id like 'mem_%' and cast(decision_payload as text) like ?").all(`%${plan.needle(kind, harness, road)}%`) as { object_id: string }[];
            for (const row of rows) console.log(`${kind}.${harness}${road} ${row.object_id}`);
        }
