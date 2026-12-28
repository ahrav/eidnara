// scan.ts LABEL: takes a snapshot of every place seat h200 scans and counts each cell's value in it.
// Places: the data root (the harness closures left out), Pi's own directory, OpenCode's config and cache directory,
// and the temporary directory's entries of Eidnara and OpenCode. For each file the raw bytes are searched (so free
// pages and a write-ahead log count); for each SQLite file each table's live rows are searched column by column;
// for each Git object store (OpenCode's snapshots) the unpacked objects are searched.
// Output: <S>/scans/LABEL.json and a snapshot under <S>/snap/LABEL.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

const S = "/data/tsw/tmp/h200.zrbA2t";
const label = process.argv[2] as string;
const root = process.argv[3] ?? "r2";
const snap = join(S, "snap", label);
mkdirSync(snap, { recursive: true });
mkdirSync(join(S, "scans"), { recursive: true });

// 1. the snapshot
const sources: Array<[string, string, string[]]> = [
    ["data", process.env.H200_DATA ?? join(S, root, "d"), ["--exclude=harness-closures", "--exclude=*.sock"]],
    ["pi", join(S, `${root}-pi-a`), []],
    ["pi2", join(S, `${root}-pi-b`), []],
    ["oc", join(S, `${root}-oc-1`), ["--exclude=cache"]],
    ["tmp-eidnara-1001", process.env.H200_SKIP_TMP_EIDNARA ? "/nonexistent" : "/data/tsw/tmp/eidnara-1001", []],
    ["tmp-opencode", "/data/tsw/tmp/opencode", []],
];
const ownTmp = process.env.H200_TMP ?? join(S, `t-${root}`);
if (existsSync(ownTmp)) {
    sources.splice(4, 2);
    sources.push(["tmp", ownTmp, []]);
}
for (const name of existsSync(ownTmp) || process.env.H200_SKIP_TMP_EIDNARA ? [] : spawnSync("bash", ["-c", "ls -d /data/tsw/tmp/eidnara-capture-* /data/tsw/tmp/eidnara-[a-z]* 2>/dev/null"], { encoding: "utf8" }).stdout.split("\n").filter(Boolean))
    sources.push([`tmp-${name.split("/").at(-1)}`, name, []]);
for (const [name, from, flags] of sources) {
    if (!existsSync(from)) continue;
    mkdirSync(join(snap, name), { recursive: true });
    spawnSync("rsync", ["-a", ...flags, `${from}/`, `${join(snap, name)}/`]);
}

// 2. the needles
interface Needle {
    cell: string;
    text: string;
}
const needles: Needle[] = [];
for (const harness of ["P", "O"] as const)
    for (let road = 1; road <= 9; road += 1)
        for (const kind of plan.VALUES) needles.push({ cell: `${kind}.${harness}${road}`, text: plan.needle(kind, harness, road) });
const stems: Needle[] = [
    { cell: "stem.K1", text: "AKIA·MADEUPSEATH2Z" },
    { cell: "stem.K1-tail", text: "MADEUPSEATH2Z" },
    { cell: "stem.K1-left-half", text: "AKIAMADEUP" },
    { cell: "stem.K1-right-half", text: "SEATH2ZPLQ" },
    { cell: "stem.K1-right-half-oc", text: "SEATH2ZOLQ" },
    { cell: "stem.K2", text: "MadeUpTokenOfSeatH200NotReal" },
    { cell: "stem.K3", text: "MadeUpKeyOfSeatH200x" },
    { cell: "stem.K3-tail", text: "NotARealKeyAtAllx" },
    { cell: "stem.K5", text: "H200madeUpNotARealKeyForTheOutsideSeatTestOnl" },
    { cell: "stem.K4", text: "H200madeUpNotARealTok" },
    { cell: "stem.N-name", text: "Quandtborg," },
    { cell: "stem.N-street", text: "Ostrowek" },
    { cell: "stem.H", text: "corp.quandtborg.internal" },
    { cell: "mark.REDACTED", text: "REDACTED" },
];
const all = [...needles, ...stems];

function count(haystack: Buffer | string, needle: string): number {
    let n = 0;
    let at = haystack.indexOf(needle);
    while (at >= 0) {
        n += 1;
        at = haystack.indexOf(needle, at + needle.length);
    }
    return n;
}

// 3. the scan
const raw: Record<string, Record<string, number>> = {};
const live: Record<string, Record<string, number>> = {};
const git: Record<string, Record<string, number>> = {};
const add = (into: Record<string, Record<string, number>>, cell: string, where: string, n: number) => {
    if (n === 0) return;
    into[cell] ??= {};
    (into[cell] as Record<string, number>)[where] = ((into[cell] as Record<string, number>)[where] ?? 0) + n;
};
const decoder = new TextDecoder("latin1");
const files: string[] = [];
const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = join(dir, entry.name);
        if (entry.isDirectory()) {
            if (entry.name === "objects" && existsSync(join(dir, "HEAD"))) {
                const dump = spawnSync("git", [`--git-dir=${dir}`, "cat-file", "--batch-all-objects", "--batch"], { maxBuffer: 1 << 30 });
                for (const needle of all) add(git, needle.cell, dir.slice(snap.length + 1), count(dump.stdout as Buffer, needle.text));
                continue;
            }
            walk(path);
        } else if (entry.isFile()) files.push(path);
    }
};
walk(snap);
const sqlite: string[] = [];
for (const file of files) {
    if (statSync(file).size > 200_000_000) continue;
    const bytes = readFileSync(file);
    const where = file.slice(snap.length + 1);
    for (const needle of all) add(raw, needle.cell, where, count(bytes, needle.text));
    if (bytes.subarray(0, 15).toString("latin1") === "SQLite format 3") sqlite.push(file);
}
const tables: Record<string, number> = {};
for (const file of sqlite) {
    const where = file.slice(snap.length + 1);
    let db: Database;
    try {
        db = new Database(file, { readonly: true });
    } catch (error) {
        tables[`${where}: unreadable ${String(error).slice(0, 80)}`] = 0;
        continue;
    }
    const names = (db.query("select name from sqlite_master where type='table' order by name").all() as { name: string }[]).map((row) => row.name);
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
                const text = typeof value === "string" ? value : value instanceof Uint8Array ? decoder.decode(value) : "";
                if (text.length === 0) continue;
                for (const needle of all) add(live, needle.cell, `${where}:${table}.${column}`, count(text, needle.text));
            }
        }
    }
    db.close();
}
writeFileSync(join(S, "scans", `${label}.json`), JSON.stringify({ label, at: new Date().toISOString(), snapshot: snap, files: files.length, tables, raw, live, git }, null, 1));
console.log(`${label}: ${files.length} files, ${sqlite.length} SQLite files; cells with raw bytes: ${Object.keys(raw).filter((cell) => !cell.startsWith("stem") && !cell.startsWith("mark")).length} of ${needles.length}`);
