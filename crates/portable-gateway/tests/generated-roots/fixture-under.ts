// Runs the cases of `root-parity.json` through the plugin's own functions under the runtime that runs this file,
// as `project-root-parity.test.ts` runs them under Bun, and prints each case whose answer differs.
// Run: bun run fixture-under.ts ../fixtures/root-parity.json
//      bun build fixture-under.ts --target node --outfile fixture-under.mjs && node fixture-under.mjs ../fixtures/root-parity.json
import { mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { type Entry, answer, buildTree, runtime } from "./trees";

const fixture = JSON.parse(readFileSync(process.argv[2] as string, "utf8"));
const base = path.join(realpathSync(mkdtempSync(path.join(tmpdir(), "root-parity-"))), "tree");
// The fixture names a directory with its parents; a generated tree names each directory.
const entries: Entry[] = [];
const made = new Set<string>();
for (const entry of fixture.tree as Array<{ dir?: string; file?: string; link?: string; to?: string }>) {
    if (entry.dir !== undefined) {
        const parts = entry.dir.split("/");
        for (let depth = 1; depth <= parts.length; depth++) {
            const dir = parts.slice(0, depth).join("/");
            if (!made.has(dir)) entries.push({ dir });
            made.add(dir);
        }
    } else if (entry.file !== undefined) entries.push({ file: entry.file });
    else entries.push({ link: entry.link as string, to: entry.to as string });
}
buildTree(base, entries);
let differing = 0;
for (const vector of fixture.cases) {
    const got = answer(base, vector.directory, vector.home).plugin;
    const expected = "root" in vector ? vector.root : vector.plugin;
    // The fixture spells the tree's own directory as the empty path.
    if ((got === "." ? "" : got) !== expected) {
        differing++;
        console.log(`differs: ${vector.name}: the plugin answers ${JSON.stringify(got)}, the vector ${JSON.stringify(expected)}`);
    }
}
rmSync(path.dirname(base), { recursive: true, force: true });
console.log(`${runtime()}: ${fixture.cases.length} cases, ${differing} differ`);
