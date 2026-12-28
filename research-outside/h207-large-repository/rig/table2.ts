// Seat h207: the result table in Markdown, from the cells of wave 1 (one run a cell).   bun table2.ts <cells dir>
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
const root = process.argv[2] as string;
type Any = Record<string, any>;
const REPOS = ["r100", "r10k", "r100k", "r100kd"];
const SETS = ["default", "all", "none"];
const mb = (kb: number): string => (kb / 1024).toFixed(0);
const samplesOf = (cell: string): Any[] => readFileSync(join(root, cell, "out/samples.jsonl"), "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));
/** The daemon's own process in a sample, without the model runners below it. */
const own = (sample: Any | undefined): Any | undefined => (sample?.daemon?.rows ?? []).find((row: Any) => String(row.cmd).includes("eidnara-host"));
const lines: string[] = [];
for (const harness of ["pi", "oc"]) {
    lines.push(`\n### ${harness === "pi" ? "Pi 1.10.0" : "OpenCode 1.19.6"}\n`);
    lines.push("| repository | switches | first request s0 / s1 / s2 (ms) | rule in s1's, s2's | daemon at rest: RSS MB, fds, threads, watches | daemon under the session (most of three samples): RSS MB, fds, threads, watches, fds on project files | harness under the session: RSS MB, fds, threads, watches | 10 min idle: CPU s daemon, harness | 1,000 files changed: CPU s daemon, harness | turn ms (median of 30) | pass ms: median, 99th (n) | context store bytes | markers in the store: sources, node_modules, build, outside, large file, changed-not-read |");
    lines.push("|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for (const repo of REPOS) {
        for (const set of SETS) {
            const cell = `${harness}-${repo}-${set}`;
            const path = join(root, cell, "out/cell.json");
            if (!existsSync(path)) continue;
            const c: Any = JSON.parse(readFileSync(path, "utf8"));
            const samples = samplesOf(cell);
            const rest = own(samples.find((s) => s.label.startsWith("at rest behind the first")));
            const under = samples.filter((s) => /under the session, turn/.test(s.label)).map(own).filter(Boolean) as Any[];
            const most = (key: string): number => Math.max(...under.map((row) => Number(row[key] ?? 0)));
            const harnessUnder: Any = c.under?.harness ?? {};
            const kinds: Any = c.markers?.distinct_by_kind ?? {};
            const store: Any = c.store ?? {};
            const context = Object.entries(store).filter(([key]) => key.startsWith("eidnara/context")).reduce((sum, [, row]) => sum + (row as Any).bytes, 0);
            const p = c.pass?.first_100_total_ms;
            lines.push(
                `| ${repo} | ${set} | ${c.s0?.first_request?.ms_since_spawn ?? "-"} / ${c.s1?.first_request?.ms_since_spawn ?? "-"} / ${c.s2?.first_request?.ms_since_spawn ?? "-"} | ${set === "none" ? "-" : `${c.s1?.first_request?.memory ? "yes" : "no"}, ${c.s2?.first_request?.memory ? "yes" : "no"}`} | ${rest ? `${mb(rest.rss_kb)}, ${rest.fds}, ${rest.threads}, ${rest.inotify_watches}` : "-"} | ${under.length ? `${mb(most("rss_kb"))}, ${most("fds")}, ${most("threads")}, ${most("inotify_watches")}, ${most("fds_under_project")}` : "-"} | ${mb(harnessUnder.rss_kb ?? 0)}, ${harnessUnder.fds}, ${harnessUnder.threads}, ${harnessUnder.inotify_watches} | ${c.idle?.daemon_cpu_s ?? "-"}, ${c.idle?.harness_cpu_s ?? "-"} | ${c.churn?.daemon_cpu_s ?? "-"}, ${c.churn?.harness_cpu_s ?? "-"} | ${c.work?.turn_ms?.median?.toFixed(0) ?? "-"} | ${p ? `${p.median}, ${p.p99} (${p.n})` : "-"} | ${context || "-"} | ${set === "none" ? "-" : `${kinds.src ?? 0}, ${kinds.mod ?? 0}, ${kinds.out ?? 0}, ${kinds.OUTSIDE ?? 0}, ${kinds.BLOB ?? 0}, ${kinds.dirty ?? 0}`} |`,
            );
        }
    }
}
console.log(lines.join("\n"));
