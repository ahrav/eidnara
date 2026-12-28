// trace-tables.ts TRACE ROOT BEFORE_COPY AFTER_COPY: reads one `strace -f -y` record of a daemon's life on the data
// root ROOT and prints (1) one line a file under the root that a system call named: opened for reading, opened for
// writing, bytes read by pread64, bytes written by pwrite64 and write, syncs, truncations, unlinks, renames; and
// (2) for each SQLite file, one line a table or index: its pages (dbstat of the copy made before the start), how many
// of them a pread64 touched, and how many pages of it (dbstat of the copy made after) a pwrite64 to the main file
// or a frame of its log named. Seat h184's measurement tool; it opens the two copies, never the root.
import { Database } from "bun:sqlite";
import { existsSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

const [trace, root, before, after] = process.argv.slice(2) as [string, string, string, string];

interface FileOps {
    openRead: number;
    openWrite: number;
    preadBytes: number;
    pwriteBytes: number;
    writeBytes: number;
    syncs: number;
    truncates: number;
    unlinks: number;
    renamedFrom: number;
    renamedTo: number;
    created: number;
}
const files = new Map<string, FileOps>();
const ops = (path: string): FileOps => {
    let entry = files.get(path);
    if (!entry) {
        entry = { openRead: 0, openWrite: 0, preadBytes: 0, pwriteBytes: 0, writeBytes: 0, syncs: 0, truncates: 0, unlinks: 0, renamedFrom: 0, renamedTo: 0, created: 0 };
        files.set(path, entry);
    }
    return entry;
};
const under = (path: string): string | undefined => (path.startsWith(`${root}/`) || path === root ? relative(root, path) || "." : undefined);

/** Page ranges by file: [offset, bytes] of each pread64 and pwrite64. */
const reads = new Map<string, Array<[number, number]>>();
const writes = new Map<string, Array<[number, number]>>();
const push = (map: Map<string, Array<[number, number]>>, path: string, offset: number, bytes: number): void => {
    const list = map.get(path) ?? [];
    list.push([offset, bytes]);
    map.set(path, list);
};

let first: number | undefined;
let last = 0;
for (const line of readFileSync(trace, "utf8").split("\n")) {
    const stamp = /^\d+\s+(\d+\.\d+) /.exec(line);
    if (stamp) {
        const at = Number(stamp[1]);
        first ??= at;
        last = at;
    }
    let match = /openat\(.*, (O_[A-Z_|0-9]+)(?:, 0[0-7]*)?\) = \d+<([^>]+)>/.exec(line);
    if (match) {
        const path = under(match[2] as string);
        if (path !== undefined) {
            const flags = match[1] as string;
            const entry = ops(path);
            if (/O_WRONLY|O_RDWR/.test(flags)) entry.openWrite += 1;
            else entry.openRead += 1;
            if (/O_CREAT/.test(flags)) entry.created += 1;
        }
        continue;
    }
    match = /(pread64|pwrite64)\(\d+<([^>]+)>, [^,]*, (\d+), (\d+)\) = (\d+)/.exec(line);
    if (match) {
        const path = under(match[2] as string);
        if (path !== undefined) {
            const done = Number(match[5]);
            if (match[1] === "pread64") {
                ops(path).preadBytes += done;
                push(reads, path, Number(match[4]), done);
            } else {
                ops(path).pwriteBytes += done;
                push(writes, path, Number(match[4]), done);
            }
        }
        continue;
    }
    match = /write\(\d+<([^>]+)>, [^)]*\) = (\d+)/.exec(line);
    if (match && !line.includes("pwrite64")) {
        const path = under(match[1] as string);
        if (path !== undefined) ops(path).writeBytes += Number(match[2]);
        continue;
    }
    match = /(fsync|fdatasync)\(\d+<([^>]+)>\)/.exec(line);
    if (match) {
        const path = under(match[2] as string);
        if (path !== undefined) ops(path).syncs += 1;
        continue;
    }
    match = /ftruncate\(\d+<([^>]+)>/.exec(line);
    if (match) {
        const path = under(match[1] as string);
        if (path !== undefined) ops(path).truncates += 1;
        continue;
    }
    match = /unlink(?:at)?\((?:AT_FDCWD[^,]*, )?"([^"]+)"/.exec(line);
    if (match && / = 0/.test(line)) {
        const path = under(match[1] as string);
        if (path !== undefined) ops(path).unlinks += 1;
        continue;
    }
    match = /rename(?:at2?)?\((?:AT_FDCWD[^,]*, )?"([^"]+)", (?:AT_FDCWD[^,]*, )?"([^"]+)"/.exec(line);
    if (match && / = 0/.test(line)) {
        const from = under(match[1] as string);
        const to = under(match[2] as string);
        if (from !== undefined) ops(from).renamedFrom += 1;
        if (to !== undefined) ops(to).renamedTo += 1;
    }
}

console.log(`# trace ${trace}: ${first === undefined ? 0 : (last - first).toFixed(3)} s between its first and last line`);
console.log("# file | opens for reading | opens for writing | created | pread64 bytes | pwrite64 bytes | write bytes | syncs | truncations | unlinks | renamed from | renamed to");
for (const [path, entry] of [...files].sort(([a], [b]) => a.localeCompare(b)))
    console.log(
        [path, entry.openRead, entry.openWrite, entry.created, entry.preadBytes, entry.pwriteBytes, entry.writeBytes, entry.syncs, entry.truncates, entry.unlinks, entry.renamedFrom, entry.renamedTo].join(" | "),
    );

/** The pages of each table and index of one SQLite file, by the dbstat table of the sqlite3 program (Bun's SQLite has none). */
function pageOwners(path: string): { pageSize: number; owner: Map<number, string>; pages: Map<string, number> } {
    const run = (sql: string): string => new TextDecoder().decode(Bun.spawnSync(["sqlite3", path, sql]).stdout);
    const pageSize = Number(run("pragma page_size").trim());
    const owner = new Map<number, string>();
    const pages = new Map<string, number>();
    for (const line of run("select name||'|'||pageno from dbstat").split("\n")) {
        const [name, pageno] = line.split("|");
        if (!name || !pageno) continue;
        owner.set(Number(pageno), name);
        pages.set(name, (pages.get(name) ?? 0) + 1);
    }
    return { pageSize, owner, pages };
}

/** The table of each index, so that an index's pages are counted beside its table's. */
function tableOf(path: string): Map<string, string> {
    const db = new Database(path);
    const map = new Map<string, string>();
    for (const row of db.query("select name, tbl_name from sqlite_master").all() as Array<{ name: string; tbl_name: string }>)
        map.set(row.name, row.tbl_name);
    db.close();
    return map;
}

for (const [rel] of [...files].filter(([path]) => /\.(db|sqlite)$/.test(path)).sort()) {
    const beforePath = join(before, rel);
    const afterPath = join(after, rel);
    if (!existsSync(beforePath) || !existsSync(afterPath)) continue;
    const was = pageOwners(beforePath);
    const is = pageOwners(afterPath);
    const tables = tableOf(afterPath);
    const readPages = new Map<string, Set<number>>();
    const writtenPages = new Map<string, Set<number>>();
    const note = (map: Map<string, Set<number>>, name: string, page: number): void => {
        const set = map.get(name) ?? new Set<number>();
        set.add(page);
        map.set(name, set);
    };
    for (const [offset, bytes] of reads.get(rel) ?? [])
        for (let page = Math.floor(offset / was.pageSize) + 1; page <= Math.floor((offset + Math.max(bytes, 1) - 1) / was.pageSize) + 1; page += 1)
            note(readPages, was.owner.get(page) ?? is.owner.get(page) ?? "(free or past the end)", page);
    for (const [offset, bytes] of writes.get(rel) ?? [])
        for (let page = Math.floor(offset / is.pageSize) + 1; page <= Math.floor((offset + Math.max(bytes, 1) - 1) / is.pageSize) + 1; page += 1)
            note(writtenPages, is.owner.get(page) ?? "(free or past the end)", page);
    // A frame of the log is a 24-byte header, whose first four bytes are the page number, and the page behind it.
    let frames = 0;
    const wal = (writes.get(`${rel}-wal`) ?? []).filter(([, bytes]) => bytes === 24);
    frames = wal.length;
    const names = new Set<string>([...was.pages.keys(), ...is.pages.keys(), ...readPages.keys(), ...writtenPages.keys()]);
    const byTable = new Map<string, { pagesBefore: number; pagesAfter: number; read: number; written: number }>();
    for (const name of names) {
        const table = tables.get(name) ?? name;
        const row = byTable.get(table) ?? { pagesBefore: 0, pagesAfter: 0, read: 0, written: 0 };
        row.pagesBefore += was.pages.get(name) ?? 0;
        row.pagesAfter += is.pages.get(name) ?? 0;
        row.read += readPages.get(name)?.size ?? 0;
        row.written += writtenPages.get(name)?.size ?? 0;
        byTable.set(table, row);
    }
    console.log(`\n# ${rel}: page size ${was.pageSize}; ${frames} frame headers written to its log; pages of each table with its indexes`);
    console.log("# table | pages before | pages after | pages a pread64 touched | pages a pwrite64 to the main file touched");
    for (const [table, row] of [...byTable].sort(([a], [b]) => a.localeCompare(b)))
        console.log([table, row.pagesBefore, row.pagesAfter, row.read, row.written].join(" | "));
}
