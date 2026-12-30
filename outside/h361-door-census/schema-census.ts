// Schema census of the outside seat h361: every table of the three stores' schemas at the checkout's commit,
// with the columns of its primary key and of each unique index, and which of them name a session, a project
// or a person. Run: bun ~/research/outside/h361/schema-census.ts /data/tsw/checkout > schema-census.tsv
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const repo = process.argv[2] ?? ".";
const stores: Array<[string, string[]]> = [
    ["memory-store", [readFileSync(`${repo}/crates/memory-store/baseline.sql`, "utf8")]],
    ["retrieval", [readFileSync(`${repo}/crates/retrieval/baseline.sql`, "utf8")]],
    [
        "kernel",
        [...readFileSync(`${repo}/crates/kernel/src/schema.rs`, "utf8").matchAll(/r#"(CREATE TABLE[\s\S]*?)"#/g)].map(
            (m) => m[1],
        ),
    ],
];

const SESSION = /session|conversation/i;
const PROJECT = /project|root|scope|domain_id|workspace/i;
const PERSON = /principal|person|reader|entity|owner_id|operator|actor/i;

function kinds(columns: string[]): string {
    const out: string[] = [];
    if (columns.some((c) => SESSION.test(c))) out.push("session");
    if (columns.some((c) => PROJECT.test(c))) out.push("project");
    if (columns.some((c) => PERSON.test(c))) out.push("person");
    return out.join("+") || "-";
}

console.log(["store", "table", "columns", "session_cols", "project_cols", "person_cols", "primary_key", "unique_keys", "key_class"].join("\t"));
for (const [store, ddl] of stores) {
    const db = new Database(":memory:");
    db.exec("PRAGMA foreign_keys=OFF");
    for (const text of ddl) {
        try {
            db.exec(text);
        } catch (error) {
            console.error(`${store}: ${String(error).slice(0, 200)}`);
        }
    }
    const tables = db
        .query("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .all() as Array<{ name: string }>;
    for (const { name } of tables) {
        const info = db.query(`SELECT name, pk FROM pragma_table_info('${name}')`).all() as Array<{ name: string; pk: number }>;
        const cols = info.map((c) => c.name);
        const pk = info.filter((c) => c.pk > 0).sort((a, b) => a.pk - b.pk).map((c) => c.name);
        const uniques: string[][] = [];
        const indexes = db.query(`SELECT name, "unique" AS u, origin FROM pragma_index_list('${name}')`).all() as Array<{ name: string; u: number; origin: string }>;
        for (const index of indexes) {
            if (!index.u || index.origin === "pk") continue;
            const members = db.query(`SELECT name FROM pragma_index_info('${index.name}') ORDER BY seqno`).all() as Array<{ name: string | null }>;
            uniques.push(members.map((m) => m.name ?? "<expr>"));
        }
        const sessionCols = cols.filter((c) => SESSION.test(c));
        const projectCols = cols.filter((c) => PROJECT.test(c));
        const personCols = cols.filter((c) => PERSON.test(c));
        // The class of the table's key: which kinds of name its primary key holds, and whether the table holds a
        // session at all.
        const keyKinds = kinds(pk);
        const keyClass = sessionCols.length === 0 ? `no-session(${keyKinds})` : `session-table:key=${keyKinds}`;
        console.log(
            [store, name, cols.length, sessionCols.join(","), projectCols.join(","), personCols.join(","), pk.join(","), uniques.map((u) => u.join(",")).join(" | "), keyClass].join("\t"),
        );
    }
}
