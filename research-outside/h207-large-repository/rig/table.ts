// Seat h207: one line a cell from the cells' out/cell.json.   bun table.ts <cells dir> [name prefix ...]
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
const root = process.argv[2] as string;
const prefixes = process.argv.slice(3);
type Any = Record<string, any>;
const mb = (kb: number | undefined): string => (kb === undefined ? "-" : (kb / 1024).toFixed(0));
const rows: string[] = [];
const head = [
    "cell", "s0 first request ms", "s1 first request ms", "memory in it", "s2 first request ms", "memory in it",
    "daemon at rest: RSS MB", "fds", "threads", "watches",
    "daemon under the session: RSS MB", "peak MB", "fds", "fds under the project", "threads", "watches",
    "harness under the session: RSS MB", "fds", "threads", "watches",
    "idle: daemon CPU s", "harness CPU s", "churn: daemon CPU s", "harness CPU s",
    "turn ms median", "pass ms median", "p99", "n",
    "store bytes (context)", "markers: src", "mod", "out", "outside", "blob", "dirty", "docs", "failed tool results", "done",
];
rows.push(head.join(" | "));
for (const name of readdirSync(root).sort()) {
    if (prefixes.length > 0 && !prefixes.some((prefix) => name.startsWith(prefix))) continue;
    const path = join(root, name, "out/cell.json");
    if (!existsSync(path)) continue;
    const c: Any = JSON.parse(readFileSync(path, "utf8"));
    const store: Any = c.store ?? {};
    const context = Object.entries(store).filter(([key]) => key.startsWith("eidnara/context")).reduce((sum, [, row]) => sum + (row as Any).bytes, 0);
    const kinds: Any = c.markers?.distinct_by_kind ?? {};
    const first100 = c.pass?.first_100_total_ms ?? {};
    rows.push(
        [
            name,
            c.s0?.first_request?.ms_since_spawn ?? "-",
            c.s1?.first_request?.ms_since_spawn ?? "-",
            c.s1?.first_request?.memory ?? "-",
            c.s2?.first_request?.ms_since_spawn ?? "-",
            c.s2?.first_request?.memory ?? "-",
            mb(c.rest0?.daemon?.rss_kb), c.rest0?.daemon?.fds ?? "-", c.rest0?.daemon?.threads ?? "-", c.rest0?.daemon?.inotify_watches ?? "-",
            mb(c.under?.daemon?.rss_kb), mb(c.before_quit?.daemon?.hwm_kb), c.under?.daemon?.fds ?? "-", c.under?.daemon?.fds_under_project ?? "-", c.under?.daemon?.threads ?? "-", c.under?.daemon?.inotify_watches ?? "-",
            mb(c.under?.harness?.rss_kb), c.under?.harness?.fds ?? "-", c.under?.harness?.threads ?? "-", c.under?.harness?.inotify_watches ?? "-",
            c.idle?.daemon_cpu_s ?? "-", c.idle?.harness_cpu_s ?? "-", c.churn?.daemon_cpu_s ?? "-", c.churn?.harness_cpu_s ?? "-",
            c.work?.turn_ms?.median?.toFixed?.(0) ?? "-", first100.median ?? "-", first100.p99 ?? "-", first100.n ?? "-",
            context || "-", kinds.src ?? 0, kinds.mod ?? 0, kinds.out ?? 0, (kinds.OUTSIDE ?? 0) + (kinds.OUTSIDEDOC ?? 0), kinds.BLOB ?? 0, kinds.dirty ?? 0, (kinds.ARCH ?? 0) + (kinds.STRUCT ?? 0),
            c.requests?.failed_tool_results ?? "-", c.done ? "yes" : c.failed ? `failed in ${c.failed.phase}` : "running",
        ].join(" | "),
    );
}
console.log(rows.join("\n"));
