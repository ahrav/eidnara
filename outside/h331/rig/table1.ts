// Seat h331: the table of the sixteen settings as the request OUTSIDE-use-table-1 holds it: bun table1.ts <replicate>
import { readFileSync } from "node:fs";
import { S } from "./lib";
const rep = process.argv[2] ?? "1";
const f = JSON.parse(readFileSync(`${S}/out/fingerprints-r${rep}.json`, "utf8")) as Record<string, Record<string, any>>;
const COMBOS = ["1111", "1110", "1101", "1100", "1011", "1010", "1001", "1000", "0111", "0110", "0101", "0100", "0011", "0010", "0001", "0000"];
const n = (v: unknown): string => Number(v ?? 0).toLocaleString("en-US");
const memoryCode = (line: string): string => (/Automatic capture is off/.test(line) ? "M0" : /(\d+) messages wait/.test(line) ? `M1w, ${/(\d+) messages wait/.exec(line)?.[1]} wait` : /Capture is on/.test(line) ? "M1" : "?");
const compactionCode = (line: string): string => (line === "" ? "C1" : /compaction\.enabled is false/.test(line) ? "Ce" : /history_summarizer\.disable is true/.test(line) ? "Cs" : "?");
const queue = (jobs: string | undefined): string => {
    if (!jobs) return "0";
    const rows = jobs.split("\n").map((l) => l.split("\t"));
    const bytes = rows.reduce((a, r) => a + Number(r[3] ?? 0), 0);
    return `${rows.reduce((a, r) => a + Number(r[2]), 0)} ${[...new Set(rows.map((r) => r[1]))].join("/")}${bytes > 0 ? `, ${n(bytes)} bytes` : ""}`;
};
const given = (g: string): string => (g.startsWith("0:") ? "0" : `${g.split(":")[0]}: ${g.split(":")[1]?.replaceAll(",", ", ")}`);
const ask = (a: string): string => (/found 0/.test(a) ? "0" : `${/found (\d+)/.exec(a)?.[1]}: ${/\[([^\]]*)\]/.exec(a)?.[1]}`);
for (const h of ["pi", "oc"]) {
    console.log(`\n**${h === "pi" ? "Pi 1.12.0" : "OpenCode 1.19.6"}.**\n`);
    console.log("| c s m e | status: memory, compaction | extraction, summarizer requests | the harness's own compaction | capture's queue | listed; the user's rules | block given S2 first, bytes: words | block given S4 first | asked in S2, S4: results | `eidnara_reduce` offered; the marked output stands until |");
    console.log("|---|---|---|---|---|---|---|---|---|---|");
    for (const combo of COMBOS) {
        const c = f[`${h}-${combo}-r${rep}`] as Record<string, any>;
        const calls = (c.calls ?? {}) as Record<string, number>;
        const offered = String(c.toolsOffered.s3).includes("eidnara_reduce");
        const until = c.foldedAt > 0 ? `yes; long turn ${c.outputLastSeenAtLongTurn}, the first summary at ${c.foldedAt}` : `no; ${c.outputLastSeenAtLongTurn} of ${c.longTurns}`;
        console.log(`| ${combo.split("").join(" ")} | ${memoryCode(c.statusMemory.s4)}; ${compactionCode(c.statusCompaction.s4)} | ${calls.memory_capture ?? 0}, ${calls.history_summarizer ?? 0} | ${(calls.oc_compaction ?? 0) + (calls.pi_compaction ?? 0)} | ${queue(c.captureJobs)} | ${/(\d+) memor/.exec(c.listHead)?.[1] ?? "0"}; ${c.listBlockLines} | ${given(c.given.s2first)} | ${given(c.given.s4first)} | ${ask(c.search.askS2)}; ${ask(c.search.askS4)} | ${offered ? "" : ""}${until} |`);
    }
}
