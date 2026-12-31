// Seat h428: the tables over the reports of mem-pi.ts, mem-oc.ts and mem-gateway.ts. bun outside/h428/rig/table.ts [--harness pi|opencode|gateway] <outDir> [<outDir> ...]
// One table for each set of cells of one build, one arm and one environment of the daemon: instant by family of words,
// the copies in the daemon's memory as the least and the most over the set's cells, the copies that a core record would
// hold, the files below the daemon's data root that hold the word, and how often the model's last request holds it.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

interface Total { copies: number; inCore: number; kinds: Record<string, number> }
interface Scan { at: string; ms: number; pid: number; who: string; totals: Record<string, Total>; stat: string; requestHolds: Record<string, number>; onDisk: Record<string, number>; cpu?: { utime: number; stime: number; hwmKb: number } }
interface Report { tag: string; arm: string; harness?: string; families?: string[]; daemonEnv?: string; commit: string; fixture: string; notes: string[]; scans: Scan[]; failed: boolean }

const PI_FAMILIES = ["lr", "ld", "la", "lg", "ur", "ud", "ua", "ty", "nv"];
const NAMES: Record<string, string> = { daemon: "daemon's", pi: "harness's (Pi's)", opencode: "harness's (OpenCode's server's)", gateway: "gateway's", "gateway-2": "second gateway's" };
const reports: Report[] = [];
const args = process.argv.slice(2);
const only = args[0] === "--harness" ? args.splice(0, 2)[1] : undefined;
const harnessOf = (report: Report) => report.harness ?? (report.arm === "G" ? "gateway" : "pi");
for (const dir of args) for (const name of readdirSync(dir).sort()) {
    if (!/^mem-pi-.*\.json$/.test(name)) continue;
    const report = JSON.parse(readFileSync(join(dir, name), "utf8")) as Report;
    if (report.scans.length > 0 && (only === undefined || harnessOf(report) === only)) reports.push(report);
}
const sets = new Map<string, Report[]>();
for (const report of reports) {
    const key = `${harnessOf(report)}, build ${report.commit || "?"}, arm ${report.arm}, daemon's environment ${report.daemonEnv || "none"}`;
    sets.set(key, [...(sets.get(key) ?? []), report]);
}
const span = (values: number[]) => (values.length === 0 ? "-" : Math.min(...values) === Math.max(...values) ? String(values[0]) : `${Math.min(...values)}..${Math.max(...values)}`);
for (const [key, cells] of sets) {
    const FAMILIES = cells[0]?.families ?? PI_FAMILIES;
    console.log(`\n## ${key}: ${cells.length} cells (${cells.map((cell) => cell.tag).join(", ")})${cells.some((cell) => cell.failed) ? " SOME FAILED" : ""}\n`);
    for (const who of ["daemon", "pi", "opencode", "gateway", "gateway-2"]) {
        const instants = [...new Set(cells.flatMap((cell) => cell.scans.filter((scan) => scan.who === who).map((scan) => scan.at)))];
        if (instants.length === 0) continue;
        console.log(`### The ${NAMES[who]} memory: copies of each word (least..most over the cells)\n`);
        console.log(`| instant | ${FAMILIES.join(" | ")} |`);
        console.log(`|---|${FAMILIES.map(() => "---").join("|")}|`);
        for (const at of instants) {
            const row = FAMILIES.map((family) => span(cells.flatMap((cell) => cell.scans.filter((scan) => scan.who === who && scan.at === at).map((scan) => scan.totals[`h428${family}${cell.tag}01q`]?.copies ?? Number.NaN)).filter((n) => !Number.isNaN(n))));
            console.log(`| ${at} | ${row.join(" | ")} |`);
        }
        console.log("");
    }
    const daemonScans = (cell: Report) => cell.scans.filter((scan) => scan.who === "daemon");
    const instants = [...new Set(cells.flatMap((cell) => daemonScans(cell).map((scan) => scan.at)))];
    console.log("### The daemon: copies in mappings that a core record would hold / files below its data root that hold the word / times the model's last request holds it\n");
    console.log(`| instant | ${FAMILIES.join(" | ")} |`);
    console.log(`|---|${FAMILIES.map(() => "---").join("|")}|`);
    for (const at of instants) {
        const row = FAMILIES.map((family) => {
            const of = (pick: (scan: Scan, word: string) => number) => span(cells.flatMap((cell) => daemonScans(cell).filter((scan) => scan.at === at).map((scan) => pick(scan, `h428${family}${cell.tag}01q`))));
            return `${of((scan, word) => scan.totals[word]?.inCore ?? 0)} / ${of((scan, word) => scan.onDisk[word] ?? 0)} / ${of((scan, word) => scan.requestHolds[word] ?? 0)}`;
        });
        console.log(`| ${at} | ${row.join(" | ")} |`);
    }
    for (const who of ["daemon", "gateway"]) {
        const whoScans = (cell: Report) => cell.scans.filter((scan) => scan.who === who);
        const whoInstants = [...new Set(cells.flatMap((cell) => whoScans(cell).map((scan) => scan.at)))];
        if (whoInstants.length === 0) continue;
        console.log(`\n### The ${who}: where the copies stand, by kind of mapping and whether a core record would hold it (summed over the cells)\n`);
        console.log("| instant | family | kind of mapping / in a core | copies |");
        console.log("|---|---|---|---|");
        for (const at of whoInstants) for (const family of FAMILIES) {
            const kinds: Record<string, number> = {};
            for (const cell of cells) for (const scan of whoScans(cell).filter((item) => item.at === at)) for (const [kind, n] of Object.entries(scan.totals[`h428${family}${cell.tag}01q`]?.kinds ?? {})) kinds[kind] = (kinds[kind] ?? 0) + n;
            for (const [kind, n] of Object.entries(kinds).sort()) console.log(`| ${at} | ${family} | ${kind} | ${n} |`);
        }
    }
    const cpu = cells.map((cell) => daemonScans(cell).at(-1)?.cpu).filter((item): item is NonNullable<Scan["cpu"]> => item !== undefined);
    if (cpu.length > 0) console.log(`\nThe daemon's CPU time at the last scan, in clock ticks (user+system): ${cpu.map((item) => item.utime + item.stime).join(", ")}; its peak resident set, kB: ${cpu.map((item) => item.hwmKb).join(", ")}`);
}
