// Seat h495's second remote, for size: every commit that a merged pull request brought to the default branch, one
// record a commit (its subject and its body), newest merge first: a tracker of about twelve times the most one Find
// takes. The memories and the questions are those of the first corpus. The 24 commits of excluded-commits.txt are
// dropped by their hashes before anything of them is kept or printed, as corpus.ts says.
// Run: bun corpus-c.ts <commit> <out dir>
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";

const [commit, out] = process.argv.slice(2);
if (!commit || !out) throw new Error("usage: bun corpus-c.ts <commit> <out dir>");
const home = "/home/tsw/research/outside";
const git = (...args: string[]) => {
    const ran = spawnSync("git", ["-C", "/data/tsw/checkout", ...args], { encoding: "utf8", maxBuffer: 1 << 28 });
    if (ran.status !== 0) throw new Error(`git ${args.join(" ")}: ${ran.stderr}`);
    return ran.stdout;
};
const ascii = (text: string) => text.replace(/[^\x20-\x7e]+/g, " ").replace(/ +/g, " ").trim();
const excluded = new Set(readFileSync(`${home}/excluded-commits.txt`, "utf8").trim().split("\n"));
type Record = { key: string; text: string };
const records: Record[] = [];
let dropped = 0;
for (const merge of git("log", "--first-parent", "--merges", "--format=%H%x09%s", commit).trim().split("\n")) {
    const [hash, subject] = merge.split("\t");
    if (!/^Merge pull request #\d+ /.test(subject ?? "") || /^Merge pull request #1448 /.test(subject ?? "")) continue;
    for (const entry of git("log", "--no-merges", "--format=%H%x09%s%x09%b%x1e", `${hash}^1..${hash}^2`).split("\x1e")) {
        const [commitHash, commitSubject, body] = entry.trim().split("\t");
        if (!commitHash || !commitSubject) continue;
        if (excluded.has(commitHash)) {
            dropped += 1;
            continue;
        }
        const lines = [ascii(commitSubject), ...(body ?? "").split("\n").map(ascii).filter((line) => line.length > 0)];
        let text = lines[0];
        for (const line of lines.slice(1)) {
            if (text.length + 1 + line.length > 4096) break;
            text += `\n${line}`;
        }
        if (text.length === 0 || text.length > 4096) continue;
        records.push({ key: `c/${commitHash.slice(0, 12)}`, text });
    }
}
mkdirSync(out, { recursive: true });
writeFileSync(`${out}/records.json`, `${JSON.stringify(records, null, 1)}\n`);
copyFileSync(`${home}/corpus/memories.json`, `${out}/memories.json`);
copyFileSync(`${home}/corpus/queries.json`, `${out}/queries.json`);
const bytes = records.reduce((sum, record) => sum + record.text.length, 0);
console.log(`commit ${commit}: ${records.length} records, text bytes ${bytes}, mean ${Math.round(bytes / records.length)}, ` +
    `longest ${Math.max(...records.map((record) => record.text.length))}, distinct keys ${new Set(records.map((record) => record.key)).size}; dropped by excluded-commits.txt: ${dropped}`);
