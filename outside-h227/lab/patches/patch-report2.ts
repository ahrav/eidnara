// patch-report2.ts: the sessions of a copy are also those that its Kernel's descriptors name
import { readFileSync, writeFileSync } from "node:fs";
const path = "/data/tsw/tmp/h227.VVhLF8/lab/report.ts";
let text = readFileSync(path, "utf8");
text = text.replace(`    .filter((entry) => ofThisLab.has(entry.session));`, ``);
text = text.replace(
    `const counts = { goneButRead: 0, keptButGone: 0, filesWithGoneWord: 0 };`,
    `for (const row of rows) for (const d of row.descriptors ?? []) for (const id of String(d.identity).match(/ses_[A-Za-z0-9]+/g) ?? []) ofThisLab.add(id);
const counts = { goneButRead: 0, keptButGone: 0, filesWithGoneWord: 0 };`,
);
text = text.replace(`for (const entry of plan) {\n    const mine = rows.filter(`, `for (const entry of plan) {\n    if (!ofThisLab.has(entry.session)) continue;\n    const mine = rows.filter(`);
writeFileSync(path, text);
