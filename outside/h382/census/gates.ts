// Marks each door at which a reader asks the transient mark, so that the compiler names every use of one.
import { readFileSync, writeFileSync } from "node:fs";
const root = "/data/tsw/checkout/crates/daemon/src/";
const marks: [string, string, string][] = [
  ["wire.rs", "    pub(crate) transient: bool,", "FlatBlock.transient"],
  ["wire.rs", "    pub(crate) fn kept_digest(&self) -> String {", "FlatBlock::kept_digest()"],
  ["wire.rs", "    pub(crate) fn kept<'t>(&self, text: &'t str) -> &'t str {", "FlatBlock::kept()"],
  ["wire.rs", "    pub(crate) fn kept_input<'t>(&self, input: &'t Value) -> &'t Value {", "FlatBlock::kept_input()"],
  ["wire.rs", "    pub(crate) fn shown_text<'t>(", "FlatBlock::shown_text()"],
  ["tool_outcome.rs", "pub(crate) fn shown_outcome(is_transient: bool, output: &memory_store::ToolOutput) -> String {", "shown_outcome()"],
  ["transient.rs", "    pub(crate) fn matches(&self, tool_name: &str) -> bool {", "TransientTools::matches()"],
  ["transient.rs", "    pub(crate) fn marks(&self, block: &WireBlock) -> bool {", "TransientTools::marks()"],
  ["transient.rs", "    pub(crate) fn without_results(&self, record: &Value) -> Option<Value> {", "TransientTools::without_results()"],
  ["transient.rs", "    pub(crate) fn cut_from(", "TransientAnswers::cut_from()"],
  ["transient.rs", "    pub(crate) fn hold(&self, mid: &str, index: usize) -> bool {", "TransientAnswers::hold()"],
  ["transient.rs", "    pub(crate) fn include(&self, mid: &str) -> bool {", "TransientAnswers::include()"],
];
for (const [file, line, name] of marks) {
  const path = root + file;
  const text = readFileSync(path, "utf8");
  const at = text.indexOf("\n" + line + "\n");
  if (at < 0) throw new Error(`not found: ${file}: ${line}`);
  if (text.indexOf("\n" + line + "\n", at + 1) >= 0) throw new Error(`twice: ${file}: ${line}`);
  const indent = line.slice(0, line.length - line.trimStart().length);
  writeFileSync(path, text.slice(0, at + 1) + `${indent}#[deprecated(note = "h382-gate ${name}")]\n` + text.slice(at + 1));
}
