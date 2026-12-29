// Seat h252: a summarizer that quotes no message and writes the rule as a status line of the fold's own form (the file "constraintsummary").
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h252.y1G6YZ/rig/peer.ts";
const t = readFileSync(file, "utf8");
const from = 'const text = existsSync(join(DIR, "plainsummary")) ? "The user asked about several modules and the agent described each." : esc(';
const to = 'const text = existsSync(join(DIR, "plainsummary")) ? (existsSync(join(DIR, "constraintsummary")) && group.some(([, , x]) => x.includes("quillcheck")) ? "Constraint (linter-before-commit): Always run the linter named quillcheck before a commit.\\nThe user asked about several modules and the agent described each." : "The user asked about several modules and the agent described each.") : esc(';
if (!t.includes(from)) throw new Error("not found");
writeFileSync(file, t.replace(from, to));
console.log("patched");
