// Seat h255: what is read of processes, files and stores. The reads change nothing (parts are seat h203's).
import { Database } from "bun:sqlite";
import { lstatSync, readdirSync, readFileSync, readlinkSync } from "node:fs";
import { join } from "node:path";

const numberOf = (text: string, key: string): number => Number(new RegExp(`^${key}:\\s+(\\d+)`, "m").exec(text)?.[1] ?? "-1");
export const quantiles = (values: number[]): { n: number; median: number; p95: number; max: number; sum: number } => {
    const sorted = [...values].sort((a, b) => a - b);
    const at = (q: number): number => sorted[Math.min(sorted.length - 1, Math.max(0, Math.ceil(q * sorted.length) - 1))] ?? -1;
    const round = (value: number): number => Math.round(value * 10) / 10;
    return { n: sorted.length, median: round(at(0.5)), p95: round(at(0.95)), max: round(sorted.at(-1) ?? -1), sum: round(values.reduce((a, b) => a + b, 0)) };
};
/** The daemon of this data root, by the executable that runs. */
export function daemonPids(data: string): number[] {
    const found: number[] = [];
    for (const name of readdirSync("/proc")) {
        if (!/^\d+$/.test(name)) continue;
        try {
            if (!readFileSync(`/proc/${name}/cmdline`, "utf8").includes("eidnara-host")) continue;
            if (readlinkSync(`/proc/${name}/exe`).startsWith(data)) found.push(Number(name));
        } catch {
            // a process that ended, or another user's
        }
    }
    return found;
}
/** `root` and every process below it. */
export function treePids(root: number): number[] {
    const parents = new Map<number, number>();
    for (const name of readdirSync("/proc")) {
        if (!/^\d+$/.test(name)) continue;
        try {
            parents.set(Number(name), numberOf(readFileSync(`/proc/${name}/status`, "utf8"), "PPid"));
        } catch {
            // ended meanwhile
        }
    }
    const tree = [root];
    for (let i = 0; i < tree.length; i += 1) for (const [pid, parent] of parents) if (parent === tree[i]) tree.push(pid);
    return tree;
}
export function processOf(pid: number): Record<string, unknown> {
    const status = readFileSync(`/proc/${pid}/status`, "utf8");
    const stat = readFileSync(`/proc/${pid}/stat`, "utf8");
    const fields = stat.slice(stat.lastIndexOf(")") + 2).split(" ");
    return {
        pid,
        what: readFileSync(`/proc/${pid}/cmdline`, "utf8").split("\0").slice(0, 4).join(" ").slice(0, 160),
        rss_kb: numberOf(status, "VmRSS"),
        anon_kb: numberOf(status, "RssAnon"),
        hwm_kb: numberOf(status, "VmHWM"),
        threads: numberOf(status, "Threads"),
        fds: readdirSync(`/proc/${pid}/fd`).length,
        cpu_ms: (Number(fields[11]) + Number(fields[12])) * 10,
    };
}
/** Each file under `root` with its size; a directory of more than 400 entries is one row with its count and sum. */
export function filesOf(root: string): { path: string; bytes: number; files?: number }[] {
    const rows: { path: string; bytes: number; files?: number }[] = [];
    const sum = (dir: string): { bytes: number; files: number } => {
        let bytes = 0;
        let files = 0;
        for (const entry of readdirSync(dir, { withFileTypes: true })) {
            const path = join(dir, entry.name);
            if (entry.isDirectory()) {
                const below = sum(path);
                bytes += below.bytes;
                files += below.files;
            } else if (entry.isFile()) {
                bytes += lstatSync(path).size;
                files += 1;
            }
        }
        return { bytes, files };
    };
    const walk = (dir: string): void => {
        try {
            const entries = readdirSync(dir, { withFileTypes: true });
            if (entries.length > 400) {
                rows.push({ path: `${dir.slice(root.length + 1)}/**`, ...sum(dir) });
                return;
            }
            for (const entry of entries) {
                const path = join(dir, entry.name);
                if (entry.isDirectory()) walk(path);
                else if (entry.isFile()) rows.push({ path: path.slice(root.length + 1), bytes: lstatSync(path).size });
            }
        } catch {
            // gone meanwhile
        }
    };
    walk(root);
    return rows;
}
/** The rows of every table of every SQLite file under `root`, and its pages: read through connections that write nothing. */
export function tablesOf(root: string, files: { path: string }[], say: (text: string) => void): Record<string, Record<string, number>> {
    const out: Record<string, Record<string, number>> = {};
    for (const { path } of files) {
        if (!/\.(db|sqlite|sqlite3)$/.test(path)) continue;
        try {
            const db = new Database(join(root, path), { readonly: true });
            try {
                db.run("PRAGMA busy_timeout = 5000");
                const counts: Record<string, number> = {};
                const names = db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").all();
                for (const { name } of names) {
                    try {
                        counts[name] = db.query<{ n: number }, []>(`SELECT count(*) AS n FROM "${name}"`).get()?.n ?? -1;
                    } catch {
                        counts[name] = -1;
                    }
                }
                for (const pragma of ["page_count", "freelist_count", "page_size"])
                    counts[`(${pragma})`] = Number(Object.values(db.query<Record<string, number>, []>(`PRAGMA ${pragma}`).get() ?? {})[0] ?? -1);
                out[path] = counts;
            } finally {
                db.close();
            }
        } catch (error) {
            out[path] = { "(unreadable)": -1 };
            say(`table read of ${path} failed: ${String(error).slice(0, 200)}`);
        }
    }
    return out;
}
