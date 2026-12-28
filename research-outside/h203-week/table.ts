// Seat h203: the day-by-day table of one run of week.ts. `bun table.ts ROOT [ROOT2]` prints markdown.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

interface Day {
    day: number;
    label: string;
    processes: Record<string, unknown>[];
    files: { path: string; bytes: number; files?: number }[];
    tables: Record<string, Record<string, number>>;
    tmp: { files: number; bytes: number };
    logs: Record<string, number>;
    waiting: number;
    calls: Record<string, number>;
    tool_search_ms: Q;
    direct: Record<string, Q & { rows?: number; answer_bytes?: number; first_ms?: number }> & { dial_and_route_ms?: number };
    probe_pi_turn_ms?: Q;
    probe_pass?: { total_ms: Q; handler_total_ms: Q };
    probe_search_tool_ms?: Q;
    probe_search_turn_ms?: Q;
    rules_typed: number;
}
interface Q {
    n: number;
    median: number;
    p99: number;
    max: number;
}
const load = (root: string): Day[] =>
    readFileSync(join(root, "out/days.jsonl"), "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as Day);
const roots = process.argv.slice(2);
const runs = roots.map(load);
const only = process.env.H203_TABLE_DAYS?.split(",").map(Number);
const days = (runs[0] as Day[]).filter((d) => !only || only.includes(d.day));
const main = (day: Day): Record<string, number> =>
    (day.processes.find((p) => String(p.cmdline ?? "").includes("serve")) ?? day.processes[0] ?? {}) as Record<string, number>;
const file = (day: Day, path: string): number => day.files.find((f) => f.path === path)?.bytes ?? 0;
const sum = (day: Day, pattern: RegExp): { bytes: number; files: number } => {
    let bytes = 0;
    let files = 0;
    for (const f of day.files)
        if (pattern.test(f.path)) {
            bytes += f.bytes;
            files += f.files ?? 1;
        }
    return { bytes, files };
};
const rows = (day: Day, db: string, table: string): number => day.tables[db]?.[table] ?? 0;
const STORE = "eidnara/context/store.db";
const KERNEL = "eidnara/context/kernel/kernel.sqlite";
const kb = (bytes: number): string => (bytes / 1024).toFixed(0);
const mb = (bytes: number): string => (bytes / 1048576).toFixed(2);
type Field = [string, (day: Day) => number | string];
const fields: Field[] = [
    ["daemon resident memory, kB (VmRSS)", (d) => main(d).rss_kb ?? -1],
    ["of it anonymous, kB (RssAnon)", (d) => main(d).rss_anon_kb ?? -1],
    ["of it file-backed, kB (RssFile)", (d) => main(d).rss_file_kb ?? -1],
    ["daemon open descriptors", (d) => main(d).fds ?? -1],
    ["of them directories of artifacts/objects/", (d) => Object.keys((main(d).fd_kinds ?? {}) as object).filter((k) => k.includes("artifacts/objects/")).length],
    ["daemon threads", (d) => main(d).threads ?? -1],
    ["daemon child processes", (d) => ((main(d).children ?? []) as unknown[]).length],
    ["store.db, MiB", (d) => mb(file(d, STORE))],
    ["store.db-wal, MiB", (d) => mb(file(d, `${STORE}-wal`))],
    ["kernel.sqlite, MiB", (d) => mb(file(d, KERNEL))],
    ["kernel.sqlite-wal, MiB", (d) => mb(file(d, `${KERNEL}-wal`))],
    ["artifact objects, files", (d) => sum(d, /artifacts\/objects\//).files],
    ["artifact objects, kB", (d) => kb(sum(d, /artifacts\/objects\//).bytes)],
    ["daemon log eidnara.log, MiB", (d) => mb(file(d, ".eidnara-coordination/eidnara.log"))],
    ["lease and lock files, count", (d) => sum(d, /\.lease$|\.lock$/).files],
    ["lease and lock files, bytes", (d) => sum(d, /\.lease$|\.lock$/).bytes],
    ["model-context-limits, files", (d) => sum(d, /model-context-limits\//).files],
    ["model_execution/, files", (d) => sum(d, /eidnara\/model_execution\//).files],
    ["sqlite-tmp/, files", (d) => sum(d, /eidnara\/sqlite-tmp\//).files],
    ["harness-closures extra-ca-*.pem, files", (d) => sum(d, /extra-ca-.*\.pem$/).files],
    ["temporary directory, files", (d) => d.tmp.files],
    ["temporary directory, MiB", (d) => mb(d.tmp.bytes)],
    ["plugin log of Pi (the rig's path), MiB", (d) => mb(d.logs.plugin_pi ?? 0)],
    ["plugin log of OpenCode (the rig's path), MiB", (d) => mb(d.logs.plugin_oc ?? 0)],
    ["store: field_scans rows", (d) => rows(d, STORE, "field_scans")],
    ["store: scan_owner_copies rows", (d) => rows(d, STORE, "scan_owner_copies")],
    ["store: scan_batches rows", (d) => rows(d, STORE, "scan_batches")],
    ["store: scan_domain_owners rows", (d) => rows(d, STORE, "scan_domain_owners")],
    ["store: tags rows", (d) => rows(d, STORE, "tags")],
    ["store: block_identities rows", (d) => rows(d, STORE, "block_identities")],
    ["store: temporal_marks rows", (d) => rows(d, STORE, "temporal_marks")],
    ["store: memory_capture_jobs rows", (d) => rows(d, STORE, "memory_capture_jobs")],
    ["store: of them waiting", (d) => d.waiting],
    ["store: history_segments rows", (d) => rows(d, STORE, "history_segments")],
    ["store: pass_trace rows", (d) => rows(d, STORE, "pass_trace")],
    ["store: cache_state rows", (d) => rows(d, STORE, "cache_state")],
    ["store: transform_session_roots rows", (d) => rows(d, STORE, "transform_session_roots")],
    ["store: free pages", (d) => rows(d, STORE, "(pragma freelist_count)")],
    ["kernel: commit_log rows", (d) => rows(d, KERNEL, "commit_log")],
    ["kernel: operation_receipts rows", (d) => rows(d, KERNEL, "operation_receipts")],
    ["kernel: object_registry rows", (d) => rows(d, KERNEL, "object_registry")],
    ["kernel: outbox rows", (d) => rows(d, KERNEL, "outbox")],
    ["kernel: change_event rows", (d) => rows(d, KERNEL, "change_event")],
    ["kernel: decisions rows", (d) => rows(d, KERNEL, "decisions")],
    ["kernel: use_outcomes rows", (d) => rows(d, KERNEL, "use_outcomes")],
    ["memories listed for p1 (rows of the list)", (d) => d.direct?.list?.rows ?? -1],
    ["list (kernel.read) ms, median of n", (d) => d.direct?.list?.median ?? -1],
    ["list (kernel.read) ms, 99th", (d) => d.direct?.list?.p99 ?? -1],
    ["search scan (gated kernel.read) ms, median", (d) => d.direct?.search_scan?.median ?? -1],
    ["search scan (gated kernel.read) ms, 99th", (d) => d.direct?.search_scan?.p99 ?? -1],
    ["status ms, median", (d) => d.direct?.status?.median ?? -1],
    ["pass of the transform (daemon's total), ms median", (d) => d.probe_pass?.total_ms.median ?? -1],
    ["pass of the transform (daemon's total), ms 99th", (d) => d.probe_pass?.total_ms.p99 ?? -1],
    ["pass handler_total, ms median", (d) => d.probe_pass?.handler_total_ms.median ?? -1],
    ["pass handler_total, ms 99th", (d) => d.probe_pass?.handler_total_ms.p99 ?? -1],
    ["probe turn in Pi (wall), ms median", (d) => d.probe_pi_turn_ms?.median ?? -1],
    ["probe turn in Pi (wall), ms 99th", (d) => d.probe_pi_turn_ms?.p99 ?? -1],
    ["search by the tool (model answer to tool result), ms median", (d) => d.probe_search_tool_ms?.median ?? -1],
    ["search by the tool, ms 99th", (d) => d.probe_search_tool_ms?.p99 ?? -1],
    ["model calls of the day: conversation", (d) => d.calls.conversation ?? 0],
    ["model calls of the day: memory_capture", (d) => d.calls.memory_capture ?? 0],
    ["model calls of the day: history_summarizer", (d) => d.calls.history_summarizer ?? 0],
];
const head = days.map((d) => (d.day === 0 ? "start" : d.label.startsWith("behind the restart") ? "restart" : `day ${d.day}`));
console.log(`| field | ${head.join(" | ")} |${runs.length > 1 ? " second run, last day | spread |" : ""}`);
console.log(`|---|${head.map(() => "---:").join("|")}|${runs.length > 1 ? "---:|---:|" : ""}`);
for (const [name, get] of fields) {
    const values = days.map((d) => {
        try {
            return String(get(d));
        } catch {
            return "?";
        }
    });
    let extra = "";
    if (runs.length > 1) {
        const other = runs[1] as Day[];
        const lastDay = days.filter((d) => !d.label.startsWith("behind the restart")).at(-1) as Day;
        const same = other.find((d) => d.day === lastDay.day && d.label === lastDay.label);
        if (same) {
            const a = Number(get(lastDay));
            const b = Number(get(same));
            const spread = a === 0 && b === 0 ? "0" : `${(((b - a) / Math.max(Math.abs(a), 1e-9)) * 100).toFixed(1)}%`;
            extra = ` ${String(get(same))} | ${spread} |`;
        } else extra = " - | - |";
    }
    console.log(`| ${name} | ${values.join(" | ")} |${extra}`);
}
for (const root of roots) {
    const starts = join(root, "out/starts.jsonl");
    if (existsSync(starts)) console.log(`\nstarts of ${root}:\n${readFileSync(starts, "utf8").trim()}`);
}
