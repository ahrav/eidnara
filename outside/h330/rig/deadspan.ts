// Seat h330 rig, part 9: bun deadspan.ts <checkout with the patch applied> <cargo check --message-format=json output>. The line spans of the functions that rustc reports as never used, by the indentation of rustfmt.
import { readFileSync } from "node:fs";
const S = process.argv[2] as string;
const lines = readFileSync(`${S}/crates/daemon/src/lib.rs`, "utf8").split("\n");
const report = readFileSync(process.argv[3] as string, "utf8").split("\n").filter((line) => line.includes('"dead_code"')).map((line) => JSON.parse(line));
const starts = new Set<number>();
for (const entry of report) for (const span of entry.message.spans) if (span.is_primary && /^\s*(pub(\([a-z]+\))? )?(async )?fn /.test(span.text[0].text)) starts.add(span.line_start);
let total = 0;
const out: string[] = [];
for (const start of [...starts].sort((a, b) => a - b)) {
    const head = lines[start - 1] as string;
    const indent = head.length - head.trimStart().length;
    let end = start;
    for (let at = start; at < lines.length; at += 1) { if ((lines[at] as string) === `${" ".repeat(indent)}}`) { end = at + 1; break; } }
    total += end - start + 1;
    out.push(`${start}-${end} (${end - start + 1} lines) ${head.trim().slice(0, 70)}`);
}
console.log(out.join("\n"));
console.log(`functions: ${starts.size}; lines in them: ${total}; dead items in all: ${report.reduce((sum, entry) => sum + entry.message.spans.filter((span: { is_primary: boolean }) => span.is_primary).length, 0)}`);
