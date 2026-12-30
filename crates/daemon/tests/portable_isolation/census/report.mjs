// Prints the census's tables as Markdown from the files that classify.mjs, scope.mjs and keys.mjs wrote.
// Usage: node report.mjs (in the directory that holds them)
import { readFileSync } from "node:fs";

const read = (file) => readFileSync(file, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));
const count = (rows, key) => rows.reduce((map, row) => map.set(key(row), (map.get(key(row)) ?? 0) + 1), new Map());

console.log("## Keys\n");
console.log("| store | tables | scope-led | scope in key | name alone | surrogate | singleton |");
console.log("| --- | --- | --- | --- | --- | --- | --- |");
for (const [label, file] of [["memory store (store.db)", "keys-store.jsonl"], ["kernel store (kernel.sqlite)", "keys-kernel.jsonl"]]) {
  const rows = read(file);
  const by = count(rows, (row) => row.class);
  const cell = (name) => by.get(name) ?? 0;
  console.log(`| ${label} | ${rows.length} | ${cell("scope-led")} | ${cell("scope-in-key")} | ${cell("name")} | ${cell("surrogate")} | ${cell("singleton")} |`);
}
const store = read("keys-store.jsonl");
const sessionLed = store.filter((row) => row.class === "name" && row.pk[0] === "session_id").map((row) => row.table);
console.log(`\nMemory store, keyed by \`session_id\` first and no scope column in the table: ${sessionLed.length} tables (${sessionLed.join(", ")}).`);
const bare = store.filter((row) => row.scope_columns.length === 0 && !row.has_session_id && row.class !== "singleton").map((row) => row.table);
console.log(`\nMemory store, no scope column and no \`session_id\`: ${bare.length} tables (${bare.join(", ")}).`);

console.log("\n## Statements\n");
console.log("| store | run | distinct DML | scope bound | name alone | nothing bound | no tenant table |");
console.log("| --- | --- | --- | --- | --- | --- | --- |");
for (const [label, st] of [["memory store", "store"], ["kernel store", "kernel"]]) {
  for (const run of ["fixture", "build", "union"]) {
    const rows = read(`scope-${st}-${run}.jsonl`);
    const unique = new Map(rows.map((row) => [row.sql, row]));
    const by = count([...unique.values()], (row) => row.binding);
    const cell = (name) => by.get(name) ?? 0;
    console.log(`| ${label} | ${run} | ${unique.size} | ${cell("scope")} | ${cell("name")} | ${cell("none")} | ${cell("no-tenant-table")} |`);
  }
}
console.log("\n| store | binding | SELECT | INSERT | UPDATE | DELETE |");
console.log("| --- | --- | --- | --- | --- | --- |");
for (const [label, st] of [["memory store", "store"], ["kernel store", "kernel"]]) {
  const rows = [...new Map(read(`scope-${st}-union.jsonl`).map((row) => [row.sql, row])).values()];
  for (const binding of ["scope", "name", "none", "no-tenant-table"]) {
    const of = rows.filter((row) => row.binding === binding);
    const by = count(of, (row) => row.kind);
    console.log(`| ${label} | ${binding} | ${by.get("SELECT") ?? 0} | ${by.get("INSERT") ?? 0} | ${by.get("UPDATE") ?? 0} | ${by.get("DELETE") ?? 0} |`);
  }
}

console.log("\n## Statements with nothing bound\n");
for (const [label, st] of [["memory store", "store"], ["kernel store", "kernel"]]) {
  const rows = [...new Map(read(`scope-${st}-union.jsonl`).map((row) => [row.sql, row])).values()]
    .filter((row) => row.binding === "none").sort((a, b) => a.sql.localeCompare(b.sql));
  console.log(`### ${label}: ${rows.length}\n`);
  rows.forEach((row, index) => console.log(`${index + 1}. \`${row.kind}\` on ${row.tables.join(", ")}: \`${row.sql.slice(0, 200)}${row.sql.length > 200 ? " ..." : ""}\``));
  console.log("");
}
