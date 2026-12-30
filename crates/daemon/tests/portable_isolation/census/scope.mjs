// Classes each traced DML statement of a store by the scope it binds.
// Usage: node scope.mjs <classified jsonl from classify.mjs> <schema jsonl from schema.mjs> <store: memory|kernel>
// Output: one JSON line a statement with `binding` (scope | name | none) and the tables it touches.
//
// A column is bound where the statement compares it for equality (`=`, `==`, `IS`, `IN`) or, in an INSERT, names
// it in the column list. `scope` columns say whose rows a table holds (a project, a workspace, a domain, a
// kernel scope); `name` columns are identifiers that a host, a harness or a producer chooses or that the store
// derives (a session id, an object id, a job id). The lists are the seat's reading of the schema at f3f162da0.
import { readFileSync } from "node:fs";

const [, , classifiedFile, schemaFile, storeKind] = process.argv;

const SCOPE = {
  memory: ["project", "project_path", "project_root", "route_project_root", "project_digest", "context_store_uuid",
    "workspace_id", "identity_scope", "scope_key", "owner_scope_id", "domain_owner_id", "compiled_project_path",
    "authority_context_store"],
  kernel: ["scope_id", "domain_id", "project_digest", "selected_project_digest", "exact_value", "dimension"],
};
// Tables that hold no row of a tenant: singletons and the stores' own bookkeeping.
const INFRA = new Set(["fence", "format_marker", "sqlite_sequence", "sqlite_master", "sqlite_schema",
  "memory_reviewer_store_identity", "memory_reviewer_retired_generation", "kernel_format_marker", "writer_fence",
  "outbox_publication", "alignment_projection_state"]);

const schema = new Map();
for (const line of readFileSync(schemaFile, "utf8").split("\n").filter(Boolean)) {
  const table = JSON.parse(line);
  schema.set(table.table, table);
}

function strip(sql) {
  return sql.replace(/--[^\n]*(\n|$)/g, " ").replace(/\/\*[\s\S]*?\*\//g, " ").replace(/'(?:[^']|'')*'/g, "''");
}

// The text without the arguments of its aggregates: `SUM(project=?1)` counts rows and binds no scope.
function withoutAggregates(text) {
  let out = "";
  let at = 0;
  const call = /\b(?:SUM|COUNT|MIN|MAX|TOTAL|AVG|GROUP_CONCAT|JSON_GROUP_ARRAY)\s*\(/gi;
  for (let match = call.exec(text); match; match = call.exec(text)) {
    let depth = 1;
    let end = call.lastIndex;
    while (end < text.length && depth > 0) {
      if (text[end] === "(") depth += 1;
      else if (text[end] === ")") depth -= 1;
      end += 1;
    }
    // A subquery inside the aggregate keeps its own predicates.
    const inner = text.slice(call.lastIndex, end - 1);
    out += text.slice(at, call.lastIndex) + (/\bSELECT\b/i.test(inner) ? inner : "") + ")";
    at = end;
    call.lastIndex = end;
  }
  return out + text.slice(at);
}

function boundColumns(sql, columns) {
  const text = withoutAggregates(strip(sql));
  const bound = new Set();
  const insert = /\bINSERT\s+(?:OR\s+\w+\s+)?INTO\s+"?\w+"?\s*(?:AS\s+\w+\s*)?\(([^)]*)\)/i.exec(text);
  const listed = insert ? insert[1].split(",").map((name) => name.trim().replace(/"/g, "")) : [];
  for (const column of columns) {
    const left = new RegExp(`(?<![A-Za-z0-9_])(?:[A-Za-z_][A-Za-z0-9_]*\\.)?"?${column}"?\\s*(?:==?|\\bIS\\b(?!\\s+NOT)(?!\\s+NULL)|\\bIN\\b)(?!\\s*(?:''|[0-9]|\\(\\s*''))`, "i");
    const right = new RegExp(`(?:==?)\\s*(?:[A-Za-z_][A-Za-z0-9_]*\\.)?"?${column}"?(?![A-Za-z0-9_(])`, "i");
    const using = new RegExp(`\\bUSING\\s*\\(\\s*${column}\\s*\\)`, "i");
    if (left.test(text) || right.test(text) || using.test(text) || listed.includes(column)) bound.add(column);
  }
  return bound;
}

for (const line of readFileSync(classifiedFile, "utf8").split("\n").filter(Boolean)) {
  const entry = JSON.parse(line);
  if (entry.class !== "dml") continue;
  const tables = (entry.tables ?? []).filter((t) => !INFRA.has(t.table) && schema.has(t.table));
  const columns = new Set();
  for (const t of tables) for (const column of schema.get(t.table).cols) columns.add(column);
  const bound = boundColumns(entry.sql, columns);
  const scopeBound = [...bound].filter((column) => SCOPE[storeKind].includes(column));
  const tablesWithScope = tables.filter((t) => schema.get(t.table).cols.some((c) => SCOPE[storeKind].includes(c))).map((t) => t.table);
  const scans = (entry.plan ?? []).filter((detail) => /^SCAN /.test(detail))
    .map((detail) => detail.replace(/^SCAN /, "").split(" ")[0])
    .filter((name) => schema.has(name) && !INFRA.has(name));
  let binding;
  if (tables.length === 0) binding = "no-tenant-table";
  else if (scopeBound.length > 0) binding = "scope";
  else if (bound.size > 0) binding = "name";
  else binding = "none";
  console.log(JSON.stringify({
    store: storeKind, kind: entry.kind, binding, scope_bound: scopeBound, bound: [...bound],
    tables: tables.map((t) => `${t.table}${t.write ? ":w" : ""}`), tables_with_scope_column: tablesWithScope,
    full_scans: scans, sql: entry.sql.replace(/\s+/g, " ").trim(),
  }));
}
