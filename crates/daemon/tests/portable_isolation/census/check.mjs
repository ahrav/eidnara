// The ratchet: holds the statements of a census against the registry of those that bind no scope.
// Usage: node check.mjs <registry.tsv> <scope jsonl of the memory store> <scope jsonl of the kernel store> [--write]
//
// Two rules. A statement that touches a tenant table and binds nothing (`none`), and a statement that touches a
// table with a scope column and binds no scope column (`name`), each has to stand in the registry, by its store
// and its text with white space made one. A statement outside the registry fails the check, and so does a row of
// the registry that no run shows where `--strict` is given. `--write` prints a registry of the census as it is,
// which keeps the reason of each row that the old registry holds.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const [, , registryFile, ...rest] = process.argv;
const files = rest.filter((arg) => !arg.startsWith("--"));
const write = rest.includes("--write");
const strict = rest.includes("--strict");

const digest = (store, sql) => createHash("sha256").update(`${store}\0${sql}`).digest("hex").slice(0, 16);
const registry = new Map();
try {
  for (const line of readFileSync(registryFile, "utf8").split("\n")) {
    if (line === "" || line.startsWith("#")) continue;
    const [id, store, rule, reason, sql] = line.split("\t");
    registry.set(id, { store, rule, reason, sql });
  }
} catch (error) {
  if (!write) throw error;
}

const owed = new Map();
for (const file of files) {
  for (const line of readFileSync(file, "utf8").split("\n").filter(Boolean)) {
    const row = JSON.parse(line);
    const unscoped = row.binding === "none" || (row.binding === "name" && row.tables_with_scope_column.length > 0);
    if (!unscoped) continue;
    const id = digest(row.store, row.sql);
    const bound = row.binding === "none" ? "binds nothing" : `binds ${row.bound.join(", ")} alone`;
    owed.set(id, { store: row.store, rule: row.binding, reason: `${bound}; on ${row.tables.join(", ")}`, sql: row.sql });
  }
}

if (write) {
  console.log("# The statements of the isolation target's census that bind no scope: id, store, rule, reason, text.");
  console.log("# `none`: touches a tenant table and binds nothing. `name`: touches a table with a scope column and binds");
  console.log("# no scope column. A statement outside this file fails `check.mjs`. Sorted by store, rule and text.");
  const rows = [...owed.entries()].sort(([, a], [, b]) =>
    `${a.store} ${a.rule} ${a.sql}`.localeCompare(`${b.store} ${b.rule} ${b.sql}`));
  for (const [id, row] of rows) {
    const reason = registry.get(id)?.reason ?? row.reason;
    console.log([id, row.store, row.rule, reason, row.sql].join("\t"));
  }
  process.exit(0);
}

const added = [...owed.entries()].filter(([id]) => !registry.has(id));
const gone = [...registry.entries()].filter(([id]) => !owed.has(id));
for (const [id, row] of added) console.log(`unregistered\t${id}\t${row.store}\t${row.rule}\t${row.reason}\t${row.sql}`);
if (strict) for (const [id, row] of gone) console.log(`not run\t${id}\t${row.store}\t${row.rule}\t${row.sql}`);
console.log(`census-check registered=${registry.size} owed=${owed.size} unregistered=${added.length} not_run=${gone.length}`);
process.exit(added.length > 0 || (strict && gone.length > 0) ? 1 : 0);
