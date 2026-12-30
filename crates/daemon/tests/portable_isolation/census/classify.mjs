// Classes each traced statement of a store by the tables it touches and by how it reaches their rows.
// Usage: node classify.mjs <store file copy> <store name in the trace> <distinct statements jsonl> > out.jsonl
// A statement is prepared against a copy of the store, so SQLite itself names the tables (EXPLAIN's OpenRead and
// OpenWrite by root page) and the access path (EXPLAIN QUERY PLAN: SCAN or SEARCH with its constrained columns).
import { DatabaseSync } from "node:sqlite";
import { readFileSync } from "node:fs";

const [, , file, store, statementsFile] = process.argv;
const db = new DatabaseSync(file, { readOnly: true });

const roots = new Map();
for (const row of db.prepare("select type, name, tbl_name, rootpage from sqlite_master where rootpage > 0").all()) {
  roots.set(row.rootpage, { type: row.type, name: row.name, table: row.tbl_name });
}
const tableNames = new Set(
  db.prepare("select name from sqlite_master where type='table'").all().map((row) => row.name),
);

const dummies = new Set();
function prepareWithDummies(sql) {
  for (let attempt = 0; attempt < 12; attempt += 1) {
    try {
      return db.prepare(sql);
    } catch (error) {
      const missing = /no such function: ([A-Za-z0-9_]+)/.exec(String(error.message));
      if (!missing || dummies.has(missing[1])) throw error;
      dummies.add(missing[1]);
      db.function(missing[1], { varargs: true, deterministic: false }, () => null);
    }
  }
  throw new Error("too many unknown functions");
}

function kindOf(sql) {
  const text = sql.replace(/--[^\n]*\n/g, " ").replace(/\/\*[\s\S]*?\*\//g, " ").trim();
  const word = (/^[A-Za-z]+/.exec(text) ?? [""])[0].toUpperCase();
  if (word === "WITH") {
    if (/\bDELETE\s+FROM\b/i.test(text)) return "DELETE";
    if (/\bUPDATE\b/i.test(text)) return "UPDATE";
    if (/\bINSERT\b/i.test(text)) return "INSERT";
    return "SELECT";
  }
  if (word === "REPLACE") return "INSERT";
  return word;
}

const lines = readFileSync(statementsFile, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));
for (const entry of lines) {
  if (entry.db !== store) continue;
  const kind = kindOf(entry.sql);
  const out = { store, kind, readonly: entry.readonly, trigger: entry.trigger, sql: entry.sql };
  if (entry.trigger !== "") {
    out.class = "trigger-subprogram";
    console.log(JSON.stringify(out));
    continue;
  }
  if (!["SELECT", "INSERT", "UPDATE", "DELETE"].includes(kind)) {
    out.class = "not-dml";
    console.log(JSON.stringify(out));
    continue;
  }
  try {
    prepareWithDummies(`EXPLAIN ${entry.sql}`);
    const opens = new Map();
    for (const op of db.prepare(`EXPLAIN ${entry.sql}`).all()) {
      // `Clear` names its root page in p1: SQLite truncates a table that a DELETE with no WHERE empties.
      const root = op.opcode === "Clear" ? op.p1
        : ["OpenRead", "OpenWrite", "ReopenIdx"].includes(op.opcode) ? op.p2 : null;
      if (root !== null) {
        const object = roots.get(root);
        if (!object) continue;
        const key = object.table;
        const seen = opens.get(key) ?? { read: false, write: false, via: new Set() };
        if (op.opcode === "OpenRead" || op.opcode === "ReopenIdx") seen.read = true;
        else seen.write = true;
        seen.via.add(object.type === "index" ? object.name : "<table>");
        opens.set(key, seen);
      }
    }
    out.tables = [...opens.entries()].map(([table, seen]) => ({ table, read: seen.read, write: seen.write, via: [...seen.via] }));
    out.plan = db.prepare(`EXPLAIN QUERY PLAN ${entry.sql}`).all().map((row) => row.detail);
    out.class = "dml";
  } catch (error) {
    out.class = "unprepared";
    out.error = String(error.message);
    out.tables = [...tableNames].filter((name) => new RegExp(`\\b${name}\\b`).test(entry.sql)).map((table) => ({ table }));
  }
  console.log(JSON.stringify(out));
}
console.error(`dummies: ${[...dummies].join(",")}`);
