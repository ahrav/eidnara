// Marks every field that holds content of a window's block, and every door at which a reader asks the transient
// mark, with `#[deprecated(note = "h382-census ..")]` or `#[deprecated(note = "h382-gate ..")]`, so that the compiler
// names each use. Each mark has to find its place exactly once: a declaration that has moved or changed ends the run
// with its name, and the census then says so in the place of a wrong count.
//
//   bun instrument.ts <repo root>
//
// It edits `crates/memory-store/src/lib.rs` and three files of `crates/daemon/src`. Take the edits back with
// `git checkout` once the check has run; they belong in no tree that a ticket lands.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = process.argv[2];
if (!root) throw new Error("usage: bun instrument.ts <repo root>");

/** The text of the item that begins with `head` at the start of a line, through the closing brace at that indent. */
function item(text: string, head: string): [number, number] {
  const at = text.indexOf("\n" + head);
  if (at < 0) throw new Error(`not found: ${head}`);
  if (text.indexOf("\n" + head, at + 1) >= 0) throw new Error(`twice: ${head}`);
  const end = text.indexOf("\n}\n", at);
  if (end < 0) throw new Error(`no end: ${head}`);
  return [at + 1, end + 2];
}

/** Replaces inside the item `head` each match of `pattern`, and holds the count of matches to `count`. */
function inItem(text: string, head: string, pattern: RegExp, to: (...found: string[]) => string, count: number): string {
  const [from, end] = item(text, head);
  let seen = 0;
  const body = text.slice(from, end).replace(pattern, (...found) => {
    seen += 1;
    return to(...(found as string[]));
  });
  if (seen !== count) throw new Error(`${head}: ${seen} places for ${pattern}, expected ${count}`);
  return text.slice(0, from) + body + text.slice(end);
}

/** Sets `mark` on its own line ahead of the one line `line`, which stands once. */
function ahead(text: string, line: string, mark: string): string {
  const at = text.indexOf("\n" + line + "\n");
  if (at < 0) throw new Error(`not found: ${line}`);
  if (text.indexOf("\n" + line + "\n", at + 1) >= 0) throw new Error(`twice: ${line}`);
  const indent = line.slice(0, line.length - line.trimStart().length);
  return text.slice(0, at + 1) + `${indent}#[deprecated(note = "${mark}")]\n` + text.slice(at + 1);
}

const census = (name: string) => `#[deprecated(note = "h382-census ${name}")]`;

// The stored forms of a block.
{
  const path = join(root, "crates/memory-store/src/lib.rs");
  let text = readFileSync(path, "utf8");
  // A member with named fields, one field a line: `text`, `signature`, `data`, `input`, `output`.
  const [from, end] = item(text, "pub enum BlockKind {");
  let member = "";
  let marked = 0;
  const lines = text.slice(from, end).split("\n").map((line) => {
    const opens = /^    (\w+) \{$/.exec(line);
    if (opens) member = opens[1];
    const field = /^        (text|signature|data|input|output): /.exec(line);
    if (field) {
      marked += 1;
      return `        ${census(`BlockKind::${member}.${field[1]}`)}\n${line}`;
    }
    const one = /^    (Media|Opaque)\((\w+)\),$/.exec(line);
    if (one) {
      marked += 1;
      return `    ${one[1]}(${census(`BlockKind::${one[1]}.0`)} ${one[2]}),`;
    }
    return line;
  });
  if (marked !== 8) throw new Error(`BlockKind: ${marked} fields marked, expected 8`);
  text = text.slice(0, from) + lines.join("\n") + text.slice(end);
  text = inItem(text, "pub struct ToolOutput {", /\n    pub kind: /, () => `\n    ${census("ToolOutput.kind")}\n    pub kind: `, 1);
  text = inItem(
    text,
    "pub enum OutputKind {",
    /(\w+) \{ (text|value|reason|blocks): /g,
    (_, member, field) => `${member} { ${census(`OutputKind::${member}.${field}`)} ${field}: `,
    7,
  );
  text = inItem(text, "pub struct ResultBlock {", /\n    pub kind: /, () => `\n    ${census("ResultBlock.kind")}\n    pub kind: `, 1);
  text = inItem(
    text,
    "pub enum ResultBlockKind {",
    /(\w+) \{ (text|media|opaque): /g,
    (_, member, field) => `${member} { ${census(`ResultBlockKind::${member}.${field}`)} ${field}: `,
    3,
  );
  text = inItem(
    text,
    "pub struct OpaqueBlock {",
    /\n    pub (source|raw|arc): /g,
    (_, field) => `\n    ${census(`OpaqueBlock.${field}`)}\n    pub ${field}: `,
    3,
  );
  text = inItem(
    text,
    "pub struct MediaBlock {",
    /\n    pub (filename|source): /g,
    (_, field) => `\n    ${census(`MediaBlock.${field}`)}\n    pub ${field}: `,
    2,
  );
  writeFileSync(path, text);
}

// The flat block of a pass, and the doors of the mark.
const daemon: [string, string, string][] = [
  ["wire.rs", "    pub bytes: Arc<str>,", "h382-census FlatBlock.bytes"],
  ["wire.rs", "    pub content_hash: [u8; 32],", "h382-census FlatBlock.content_hash"],
  ["wire.rs", "    pub wire: SharedWireBlock,", "h382-census FlatBlock.wire"],
  ["wire.rs", "    pub(crate) fn text(&self) -> &str {", "h382-census FlatBlock::text()"],
  ["wire.rs", "    pub fn bytes(&self) -> &str {", "h382-census FlatBlock::bytes()"],
  ["wire.rs", "    pub(crate) transient: bool,", "h382-gate FlatBlock.transient"],
  ["wire.rs", "    pub(crate) fn kept_digest(&self) -> String {", "h382-gate FlatBlock::kept_digest()"],
  ["wire.rs", "    pub(crate) fn kept<'t>(&self, text: &'t str) -> &'t str {", "h382-gate FlatBlock::kept()"],
  ["wire.rs", "    pub(crate) fn kept_input<'t>(&self, input: &'t Value) -> &'t Value {", "h382-gate FlatBlock::kept_input()"],
  ["wire.rs", "    pub(crate) fn shown_text<'t>(", "h382-gate FlatBlock::shown_text()"],
  ["tool_outcome.rs", "pub(crate) fn shown_outcome(is_transient: bool, output: &memory_store::ToolOutput) -> String {", "h382-gate shown_outcome()"],
  ["transient.rs", "    pub(crate) fn matches(&self, tool_name: &str) -> bool {", "h382-gate TransientTools::matches()"],
  ["transient.rs", "    pub(crate) fn marks(&self, block: &WireBlock) -> bool {", "h382-gate TransientTools::marks()"],
  ["transient.rs", "    pub(crate) fn without_results(&self, record: &Value) -> Option<Value> {", "h382-gate TransientTools::without_results()"],
  ["transient.rs", "    pub(crate) fn cut_from(", "h382-gate TransientAnswers::cut_from()"],
  ["transient.rs", "    pub(crate) fn hold(&self, mid: &str, index: usize) -> bool {", "h382-gate TransientAnswers::hold()"],
  ["transient.rs", "    pub(crate) fn include(&self, mid: &str) -> bool {", "h382-gate TransientAnswers::include()"],
];
let doors = 0;
for (const [file, line, mark] of daemon) {
  const path = join(root, "crates/daemon/src", file);
  const isDoor = mark.startsWith("h382-gate");
  try {
    writeFileSync(path, ahead(readFileSync(path, "utf8"), line, mark));
    doors += Number(isDoor);
  } catch (error) {
    // A commit ahead of a door has none to count; a content field that is gone ends the run.
    if (!isDoor) throw error;
    console.error(`no such door at this commit: ${mark.slice("h382-gate ".length)}`);
  }
}
console.error(`marked 25 stored fields, 5 of the flat block and ${doors} doors of the mark`);
