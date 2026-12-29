// h292: seeds the thirty statements into data root A in the round-robin order and keeps the printed keys.
import { writeFileSync } from "node:fs";
import { S, seed } from "./gw";
import { SEED_ORDER, STATEMENTS } from "./world";

const ROOT = (process.argv[2] ?? "A") as "A" | "Z" | "B" | "C" | "D";
const keys: Record<string, { object_id: string; revision: number; workspace: string }> = {};
const log: string[] = [];
const ORDER = ROOT === "D" ? [1, 2, 3, 4, 5].flatMap((n) => ["P", "S", "T", "J", "M", "O"].map((r) => `${r}${n}`)) : SEED_ORDER;
for (const id of ORDER) {
    const s = STATEMENTS.find((x) => x.id === id);
    if (!s) throw new Error(id);
    const statement: Record<string, unknown> = {
        workspace: s.workspace,
        existing_project: false,
        write: {
            put: {
                name: `h292-${s.id}`,
                memory: { category: s.category, summary: s.summary, rationale: s.rationale, source_kind: "user", lineage: "eidnara_memory" },
            },
        },
    };
    if (s.author) statement.author = s.author;
    if (s.own) statement.own = true;
    const r = seed(ROOT, statement);
    log.push(`${id} ${JSON.stringify(statement)}\n  -> status ${r.status} ${r.out} ${r.err}`);
    if (r.status !== 0) continue;
    const printed = JSON.parse(r.out);
    keys[id] = { object_id: printed.object_id, revision: printed.revision, workspace: s.workspace };
}
writeFileSync(`${S}/keys-${ROOT}.json`, JSON.stringify(keys, null, 1));
writeFileSync(`${S}/seed-${ROOT}.log`, `${log.join("\n")}\n`);
console.log(`${Object.keys(keys).length} of ${SEED_ORDER.length} seeded`);
