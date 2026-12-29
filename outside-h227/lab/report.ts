// report.ts OBS [TAG...]: what a copy of the data root (<S>/obs/OBS/d) answers for the planted texts of the states
// TAG: for each capture the read by its evidence id (the tree's own KernelStore::read_artifact, through evprobe),
// whether its row ended, the live rows that cite it, whether its object stands, the rows of the Memory Store that
// hold the capture's session id, and the files of the copy that hold the text's made-up word as plain bytes.
// The words are searched in the copy as it was made; the Kernel is opened and the tables are read in a second copy.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";

const S = "/data/tsw/tmp/h227.VVhLF8";
const [obs, ...tags] = process.argv.slice(2);
const root = join(S, "obs", obs as string, "d");
if (!existsSync(root)) {
    console.log(`NO COPY: ${root}`);
    process.exit(2);
}
// The sessions of the lab that laid this root: the second lab's roots are copied under "r2-".
const labOut = join(S, String(obs).startsWith("r2-") ? "lab2" : "lab", "out");
const ofThisLab = new Set<string>();
for (const name of readdirSync(labOut)) for (const id of readFileSync(join(labOut, name), "utf8").match(/ses_[A-Za-z0-9]+/g) ?? []) ofThisLab.add(id);
const plan = readFileSync(join(S, "plan.jsonl"), "utf8")
    .split("\n")
    .filter((line) => line.length > 0)
    .map((line) => JSON.parse(line))
    .filter((entry) => tags.length === 0 || tags.includes(entry.tag))

const short = (path: string): string =>
    path
        .replace(`${root}/`, "")
        .replace("eidnara/context/kernel/artifacts/objects/", "object:")
        .replace(/object:(..)\/(.{6}).*/, "object:$1$2")
        .replace("eidnara/context/kernel/", "kernel/")
        .replace("eidnara/context/", "")
        .replace("eidnara/", "");
const holding = new Map<string, string[]>();
for (const entry of plan) {
    if (holding.has(entry.word)) continue;
    const held = spawnSync("grep", ["-rlaF", entry.word, root], { encoding: "utf8" })
        .stdout.split("\n")
        .filter((line) => line.length > 0)
        .map(short)
        .sort();
    holding.set(entry.word, held);
}
const probeRoot = join(S, "obs", obs as string, "probe");
rmSync(probeRoot, { recursive: true, force: true });
spawnSync("cp", ["-a", root, probeRoot]);
const probe = spawnSync(join(S, "evprobe-target/release/evprobe"), [probeRoot], { encoding: "utf8", maxBuffer: 1 << 28 });
const rows = probe.stdout
    .split("\n")
    .filter((line) => line.startsWith("{"))
    .map((line) => JSON.parse(line));
if (rows.some((row) => row.open) || probe.status !== 0) console.log(`KERNEL OPEN FAILED: ${probe.stdout.slice(0, 300)} ${probe.stderr.slice(0, 300)}`);

/** The rows of the Memory Store's tables that hold `needle` in a cell, as `table:count`. */
function storeRows(needle: string): string {
    const path = join(probeRoot, "eidnara/context/store.db");
    if (!existsSync(path)) return "no-store";
    const found: string[] = [];
    try {
        const db = new Database(path);
        const tables = db.query("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'").all() as { name: string }[];
        for (const { name } of tables) {
            let count = 0;
            try {
                for (const row of db.query(`SELECT * FROM "${name}"`).iterate() as Iterable<Record<string, unknown>>) {
                    const hit = Object.values(row).some((value) =>
                        typeof value === "string" ? value.includes(needle) : value instanceof Uint8Array ? Buffer.from(value).includes(needle) : false,
                    );
                    if (hit) count += 1;
                }
            } catch {
                continue;
            }
            if (count > 0) found.push(`${name}:${count}`);
        }
        db.close();
    } catch (error) {
        return `store-open-failed:${String(error).slice(0, 80)}`;
    }
    return found.length === 0 ? "none" : found.join(",");
}

for (const row of rows) for (const d of row.descriptors ?? []) for (const m of String(d.identity).matchAll(/session_id=(\S+)/g)) ofThisLab.add(m[1] as string);
const counts = { goneButRead: 0, keptButGone: 0, filesWithGoneWord: 0 };
const storeOf = new Map<string, string>();
for (const entry of plan) {
    if (!ofThisLab.has(entry.session)) continue;
    const mine = rows.filter(
        (row) => row.digest === entry.digest && row.descriptors.some((d: any) => String(d.identity).includes(`session_id=${entry.session} `)),
    );
    const evidence =
        mine.length === 0
            ? "no-evidence-row"
            : mine
                  .map((row) => {
                      const descriptor = row.descriptors.find((d: any) => String(d.identity).includes(`session_id=${entry.session} `));
                      const citing = row.cited_by.filter((c: any) => c.ended === null).map((c: any) => `${c.table}:${String(c.object_id).slice(0, 12)}`);
                      return `${row.read}${row.ended === null ? "" : `(ended@${row.ended})`} desc:${descriptor?.ended === null ? "live" : `ended@${descriptor?.ended}`} cited:[${citing.join(",")}] ${row.object_file.startsWith("stands") ? "object:stands" : "object:absent"}`;
                  })
                  .join(" | ");
    const read = mine.some((row) => String(row.read).startsWith("bytes"));
    const expectGone = String(entry.expect).startsWith("gone");
    const expectKept = String(entry.expect).startsWith("kept");
    if (expectGone && read) counts.goneButRead += 1;
    if (expectKept && !read) counts.keptButGone += 1;
    if (!storeOf.has(entry.session)) storeOf.set(entry.session, storeRows(entry.session));
    const files = holding.get(entry.word) ?? [];
    if (expectGone && entry.kind === "plain") counts.filesWithGoneWord += files.length;
    console.log(
        `${entry.tag}\t${entry.kind}\t${String(entry.session).slice(0, 12)}\t${entry.expect}\t${evidence}\tstore-rows-of-session:[${storeOf.get(entry.session)}]\tfiles:[${files.join(", ")}]`,
    );
}
console.log(JSON.stringify(counts));
rmSync(probeRoot, { recursive: true, force: true });
