// Seat h252: resume by the number of Pi's session file, and by a record of this run for OpenCode.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h252.y1G6YZ/rig/steps.ts";
let t = readFileSync(file, "utf8");
const pairs: Array<[string, string]> = [
    ["const file = readdirSync(dir).filter((f) => f.endsWith(\".jsonl\")).sort()[ORDER[resume] ?? 0];", "const file = readdirSync(dir).filter((f) => f.endsWith(\".jsonl\")).sort()[/^\\d+$/.test(resume) ? Number(resume) : (ORDER[resume] ?? 0)];"],
    ["const first = readFileSync(`${root}/${cell}-${resume}.jsonl`, \"utf8\")", "const record = existsSync(`${root}/${runLabel}-${resume}.jsonl`) ? `${root}/${runLabel}-${resume}.jsonl` : `${root}/${cell}-${resume}.jsonl`;\n        const first = readFileSync(record, \"utf8\")"],
];
for (const [from, to] of pairs) {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 70)}`);
    t = t.replace(from, to);
}
writeFileSync(file, t);
console.log("patched", existsSync(file));
