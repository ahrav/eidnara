// scan.ts STATE_DIR LABEL [NEEDLES_JSON]: counts each needle in every place of one state of seat h232's lab.
// STATE_DIR holds d (the data root), pi (Pi's own directory), oc (OpenCode's config and cache), tmp (the lab's
// temporary directory). For each file the raw bytes are searched (so free pages and a write-ahead log count); for
// each SQLite file each table's live rows are searched column by column; for each Git object store (OpenCode's
// snapshots) the unpacked objects are searched. After seat h200's scan.ts.
// Output: <S>/scans/LABEL.json.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const S = "/data/tsw/tmp/h232.s3sLaR";
const source = process.argv[2] as string;
const label = process.argv[3] as string;
const needlesFile = process.argv[4] ?? join(S, "needles.json");
mkdirSync(join(S, "scans"), { recursive: true });
// The scan opens each SQLite file, which leaves a write-ahead log and a shared-memory file beside it, so it works on a
// copy of its own and leaves the state as it stands.
const state = join(S, "scan-work", label);
spawnSync("rm", ["-rf", state]);
mkdirSync(state, { recursive: true });
spawnSync("rsync", ["-a", `${source}/`, `${state}/`]);

interface Needle {
    group: string;
    name: string;
    text: string;
}
const WORDS: Needle[] = [
    { group: "P.word", name: "vorpaquin", text: "vorpaquin" },
    { group: "O.word", name: "selmbrudak", text: "selmbrudak" },
    { group: "P.rule", name: "the rule sentence, both revisions", text: "ledger export through the vorpaquin relay" },
    { group: "O.rule", name: "the rule sentence, both revisions", text: "invoice archive on the selmbrudak volume" },
    { group: "P.new1", name: "kestrimol", text: "kestrimol" },
    { group: "O.new1", name: "dravenquil", text: "dravenquil" },
    { group: "P.new2", name: "tamberlux", text: "tamberlux" },
    { group: "O.new2", name: "ospreywick", text: "ospreywick" },
];
let needles: Needle[] = [...WORDS];
if (existsSync(needlesFile)) needles = [...WORDS, ...(JSON.parse(readFileSync(needlesFile, "utf8")) as Needle[])];

function count(haystack: Buffer | string, needle: string | Buffer): number {
    let n = 0;
    let at = haystack.indexOf(needle as any);
    while (at >= 0) {
        n += 1;
        at = haystack.indexOf(needle as any, at + needle.length);
    }
    return n;
}

const files: string[] = [];
const gitStores: string[] = [];
const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = join(dir, entry.name);
        if (entry.isDirectory()) {
            if (entry.name === "objects" && existsSync(join(dir, "HEAD"))) {
                gitStores.push(dir);
                continue;
            }
            if (entry.name === "harness-closures" || entry.name === "node_modules") continue;
            walk(path);
        } else if (entry.isFile()) files.push(path);
    }
};
walk(state);

// The place of a file: its path with every long hexadecimal run folded, so the object files of one kind are one place.
const place = (file: string): string =>
    file
        .slice(state.length + 1)
        .replace(/[0-9a-f]{32,}/g, "H")
        .replace(/objects\/[0-9a-f]{2}\/H/, "objects/HH/H")
        .replace(/\d{4}-\d{2}-\d{2}T[\d-]+Z_[0-9a-f-]{36}/, "SESSION");

const raw: Record<string, Record<string, number>> = {};
const rawFiles: Record<string, Record<string, number>> = {};
const live: Record<string, Record<string, number>> = {};
const git: Record<string, Record<string, number>> = {};
const add = (into: Record<string, Record<string, number>>, group: string, where: string, n: number) => {
    if (n === 0) return;
    into[group] ??= {};
    (into[group] as Record<string, number>)[where] = ((into[group] as Record<string, number>)[where] ?? 0) + n;
};
const decoder = new TextDecoder("latin1");
const sqlite: string[] = [];
const objectKinds: Record<string, Record<string, number>> = {};
for (const file of files) {
    if (statSync(file).size > 400_000_000) continue;
    const bytes = readFileSync(file);
    const where = place(file);
    let any = false;
    for (const needle of needles) {
        const n = count(bytes, needle.text) + (needle.group.endsWith("digest") ? count(bytes, Buffer.from(needle.text, "hex")) : 0);
        if (n > 0) {
            add(raw, needle.group, where, n);
            add(rawFiles, needle.group, where, 1);
            any = true;
        }
    }
    if (bytes.subarray(0, 15).toString("latin1") === "SQLite format 3") sqlite.push(file);
    // An artifact object: say what kind of text it is, for the words alone.
    if (any && where.includes("artifacts/objects/")) {
        const text = bytes.toString("utf8");
        const kind = text.startsWith("{")
            ? text.includes('"recorded_by":"change_detection"')
                ? "rationale-of-review-row"
                : text.includes('"quote"')
                  ? "rationale-with-quote"
                  : "json-other"
            : text.startsWith("User stated: ")
              ? "summary-user-stated"
              : text.startsWith("Assistant reported: ")
                ? "summary-assistant-reported"
                : text.startsWith("It says: ") || text.includes("Ops handbook")
                  ? "tool-result-or-reply"
                  : "plain-text";
        for (const needle of WORDS) if (count(bytes, needle.text) > 0) add(objectKinds, needle.group, kind, 1);
    }
}
const tables: Record<string, number> = {};
for (const file of sqlite) {
    const where = place(file);
    let db: Database;
    try {
        db = new Database(file, { readonly: true });
    } catch (error) {
        tables[`${where}: unreadable ${String(error).slice(0, 80)}`] = 0;
        continue;
    }
    let names: string[] = [];
    try {
        names = (db.query("select name from sqlite_master where type='table' order by name").all() as { name: string }[]).map((row) => row.name);
    } catch (error) {
        tables[`${where}: unreadable ${String(error).slice(0, 80)}`] = 0;
    }
    for (const table of names) {
        let rows: Record<string, unknown>[];
        try {
            rows = db.query(`select * from "${table}"`).all() as Record<string, unknown>[];
        } catch (error) {
            tables[`${where}:${table} unreadable ${String(error).slice(0, 60)}`] = 0;
            continue;
        }
        tables[`${where}:${table}`] = rows.length;
        for (const row of rows) {
            for (const [column, value] of Object.entries(row)) {
                let text = "";
                if (typeof value === "string") text = value;
                else if (value instanceof Uint8Array) text = `${decoder.decode(value)}\u0000${Buffer.from(value).toString("hex")}`;
                if (text.length === 0) continue;
                for (const needle of needles) if (text.includes(needle.text)) add(live, needle.group, `${where}:${table}.${column}`, 1);
            }
        }
    }
    db.close();
}
for (const dir of gitStores) {
    const dump = spawnSync("git", [`--git-dir=${dir}`, "cat-file", "--batch-all-objects", "--batch"], { maxBuffer: 1 << 30 });
    for (const needle of needles) add(git, needle.group, place(dir), count(dump.stdout as Buffer, needle.text));
}
const sha = createHash("sha256");
for (const file of files.sort()) sha.update(file.slice(state.length)).update(String(statSync(file).size));
writeFileSync(
    join(S, "scans", `${label}.json`),
    JSON.stringify({ label, at: new Date().toISOString(), state: source, files: files.length, sqlite: sqlite.map(place), gitStores: gitStores.map(place), tables, raw, rawFiles, live, git, objectKinds }, null, 1),
);
console.log(`${label}: ${files.length} files, ${sqlite.length} SQLite files, ${gitStores.length} Git stores, ${needles.length} needles`);
spawnSync("rm", ["-rf", state]);
