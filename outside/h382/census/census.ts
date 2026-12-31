// Census of the readers of a window block's content: one row a site that the compiler named, with the function that
// holds it and the words by which that function asks the transient mark. Run with Bun; reads the TSV that `jq` made of
// `cargo check --message-format=json` on a tree whose content fields carry `#[deprecated(note = "h382-census ..")]`.
//
//   bun census.ts <repo root> <census.tsv> > sites.tsv
import { readFileSync } from "node:fs";
import { join } from "node:path";

const [root, tsv] = process.argv.slice(2);
if (!root || !tsv) throw new Error("usage: bun census.ts <repo root> <census.tsv>");

const ASKS = [
  "transient",
  "kept(",
  "kept_input(",
  "kept_digest(",
  "shown_text(",
  "shown_outcome(",
  ".marks(",
  ".hold(",
  "withheld",
  "TRANSIENT_DIGEST",
  "without_results(",
  "cut_from(",
];

type Fn = { name: string; start: number; end: number; indent: number };
const files = new Map<string, { lines: string[]; fns: Fn[] }>();

const FN = /^(\s*)(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:extern\s+"[^"]*"\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)/;

function load(file: string) {
  let entry = files.get(file);
  if (entry) return entry;
  const lines = readFileSync(join(root, file), "utf8").split("\n");
  const fns: Fn[] = [];
  for (let at = 0; at < lines.length; at++) {
    const found = FN.exec(lines[at]);
    if (!found) continue;
    const indent = found[1].length;
    // A formatted function ends at the first later line that is its indentation and a closing brace; a declaration
    // without a body ends on its own line.
    let end = at;
    let opened = false;
    for (let to = at; to < lines.length; to++) {
      if (lines[to].includes("{")) opened = true;
      if (!opened && lines[to].trimEnd().endsWith(";")) {
        end = to;
        break;
      }
      if (to > at && lines[to].startsWith(" ".repeat(indent) + "}") && lines[to].length - lines[to].trimStart().length === indent) {
        end = to;
        break;
      }
      // A one-line function.
      if (to === at && opened && lines[to].trimEnd().endsWith("}")) {
        end = to;
        break;
      }
    }
    fns.push({ name: found[2], start: at + 1, end: end + 1, indent });
  }
  entry = { lines, fns };
  files.set(file, entry);
  return entry;
}

function holder(file: string, line: number): Fn | undefined {
  const { fns } = load(file);
  // The innermost function whose lines hold the site.
  let best: Fn | undefined;
  for (const fn of fns) {
    if (fn.start <= line && line <= fn.end && (!best || fn.start >= best.start)) best = fn;
  }
  return best;
}

const out: string[] = [];
out.push(["crate", "file", "line", "col", "field", "fn", "fn_start", "fn_end", "asks", "wildcard", "text"].join("\t"));
for (const row of readFileSync(tsv, "utf8").split("\n")) {
  if (!row) continue;
  const [crate, field, where, text] = row.split("\t");
  const [file, line, col] = where.split(":");
  const fn = holder(file, Number(line));
  const { lines } = load(file);
  const body = fn ? lines.slice(fn.start - 1, fn.end).join("\n") : "";
  const asks = ASKS.filter((word) => body.includes(word));
  // A pattern that binds nothing reads nothing: `Media(_)`, `Opaque(_)`, `field: _`.
  const from = (text ?? "").indexOf(field.split("::").pop()!.split(".")[0]);
  const source = lines[Number(line) - 1] ?? "";
  const behind = source.slice(Number(col) - 1);
  const wildcard = /^_\s*[),]/.test(behind) || /^[A-Za-z_]+\s*:\s*_\s*[,}]/.test(behind) ? "wildcard" : "";
  void from;
  out.push(
    [crate, file, line, col, field, fn?.name ?? "?", fn?.start ?? "", fn?.end ?? "", asks.join(" "), wildcard, (text ?? "").slice(0, 140)].join("\t"),
  );
}
console.log(out.join("\n"));
