// The key census: each table of a store by where scope stands in its keys.
// Usage: node keys.mjs <schema jsonl from schema.mjs> <store: memory|kernel>
// Classes: `scope-led` (the primary key's first column is a scope column), `scope-in-key` (a scope column stands in
// the primary key or in a unique index, not first), `name` (keys of names alone: identifiers that a host, a harness
// or a producer chooses, or that code derives), `surrogate` (an integer row id and no unique name), `singleton`
// (one row, or the store's own bookkeeping).
import { readFileSync } from "node:fs";

const [, , schemaFile, storeKind] = process.argv;
const SCOPE = {
  memory: ["project", "project_path", "project_root", "route_project_root", "project_digest", "context_store_uuid",
    "workspace_id", "identity_scope", "scope_key", "owner_scope_id", "domain_owner_id"],
  kernel: ["scope_id", "domain_id", "project_digest"],
};
const SINGLETON = new Set(["fence", "format_marker", "sqlite_sequence", "memory_reviewer_store_identity",
  "memory_reviewer_retired_generation", "kernel_format_marker", "writer_fence", "outbox_publication",
  "alignment_projection_state"]);

const rows = [];
for (const line of readFileSync(schemaFile, "utf8").split("\n").filter(Boolean)) {
  const t = JSON.parse(line);
  const scope = SCOPE[storeKind];
  const uniques = t.uniques.filter((u) => u.origin !== "pk").map((u) => u.cols);
  const keyColumns = new Set([...t.pk, ...uniques.flat()]);
  const scopeColumns = t.cols.filter((c) => scope.includes(c));
  let cls;
  if (SINGLETON.has(t.table)) cls = "singleton";
  else if (t.pk.length > 0 && scope.includes(t.pk[0])) cls = "scope-led";
  else if ([...keyColumns].some((c) => scope.includes(c))) cls = "scope-in-key";
  else if (t.pk.length === 1 && /^(id|rowid|feed_seq|session_seq|outbox_position|commit_seq)$/.test(t.pk[0]) && uniques.length === 0) cls = "surrogate";
  else cls = "name";
  rows.push({ store: storeKind, table: t.table, class: cls, pk: t.pk, uniques, scope_columns: scopeColumns,
    has_session_id: t.cols.includes("session_id") });
}
for (const row of rows) console.log(JSON.stringify(row));
