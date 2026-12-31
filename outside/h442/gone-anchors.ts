// Outside seat h442: the bare `file:line` citations of every tracked Markdown file whose file no
// tracked path ends with, counted with the repository's own reader (`findAnchors`).
// usage: bun gone-anchors.ts <repository root>
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { findAnchors } from "../../scripts/check-doc-anchors.ts";

const root = process.argv[2];
const tracked = Bun.spawnSync(["git", "-C", root, "ls-files"]).stdout.toString().split("\n").filter(Boolean);
const paths = new Set(tracked);
const byDoc = new Map<string, number>();
const byFile = new Map<string, number>();
let all = 0;
let gone = 0;
for (const doc of tracked.filter((path) => path.endsWith(".md"))) {
    for (const anchor of findAnchors(readFileSync(join(root, doc), "utf8"))) {
        if (anchor.form !== "bare") continue;
        all += 1;
        const suffix = `/${anchor.path}`;
        if (paths.has(anchor.path) || tracked.some((candidate) => candidate.endsWith(suffix))) continue;
        gone += 1;
        byDoc.set(doc, (byDoc.get(doc) ?? 0) + 1);
        byFile.set(anchor.path, (byFile.get(anchor.path) ?? 0) + 1);
    }
}
console.log(`bare citations: ${all}; of them naming a file that no tracked path ends with: ${gone}, in ${byDoc.size} documents, of ${byFile.size} file names`);
const top = (map: Map<string, number>) => [...map].sort((a, b) => b[1] - a[1]).slice(0, 12);
console.log("by cited file:");
for (const [name, count] of top(byFile)) console.log(`  ${count}\t${name}`);
console.log("by document:");
for (const [name, count] of top(byDoc)) console.log(`  ${count}\t${name}`);
