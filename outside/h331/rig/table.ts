// Seat h331: the table of the sixteen settings, a harness: bun table.ts <replicate> > out/table-r<replicate>.md
import { readFileSync } from "node:fs";
import { S } from "./lib";

const rep = process.argv[2] ?? "1";
const f = JSON.parse(readFileSync(`${S}/out/fingerprints-r${rep}.json`, "utf8")) as Record<string, Record<string, any>>;
const COMBOS = ["1111", "1110", "1101", "1100", "1011", "1010", "1001", "1000", "0111", "0110", "0101", "0100", "0011", "0010", "0001", "0000"];
const n = (v: unknown): string => Number(v ?? 0).toLocaleString("en-US");
const memoryCode = (line: string): string => {
    if (/Automatic capture is off/.test(line)) return "M0";
    const waits = /(\d+) messages wait/.exec(line)?.[1];
    if (waits) return `M1w (${waits} wait)`;
    return /Capture is on/.test(line) ? "M1" : `? ${line.slice(0, 40)}`;
};
const compactionCode = (line: string): string => (line === "" ? "none" : /compaction\.enabled is false/.test(line) ? "Ce" : /history_summarizer\.disable is true/.test(line) ? "Cs" : `? ${line.slice(0, 40)}`);
const queue = (jobs: string | undefined): string => {
    if (!jobs) return "0";
    const rows = jobs.split("\n").map((l) => l.split("\t"));
    const total = rows.reduce((a, r) => a + Number(r[2]), 0);
    const bytes = rows.reduce((a, r) => a + Number(r[3] ?? 0), 0);
    const state = [...new Set(rows.map((r) => r[1]))].join("/");
    return `${total} ${state}${bytes > 0 ? `, ${n(bytes)} bytes` : ""}`;
};
const given = (g: string): string => {
    const [bytes, words] = g.split(":");
    return bytes === "0" ? "0" : `${bytes} (${words})`;
};
const ask = (a: string): string => (/found 0/.test(a) ? "0" : /found (\d+) \[([^\]]*)\]/.exec(a) ? `${/found (\d+)/.exec(a)?.[1]}: ${/\[([^\]]*)\]/.exec(a)?.[1]}` : a);
for (const h of ["pi", "oc"]) {
    console.log(`\n**${h === "pi" ? "Pi 1.12.0" : "OpenCode 1.19.6"}, run ${rep}.**\n`);
    console.log("| c s m e | status, memory line | status, compaction line | extraction calls | summarizer calls | harness's own compaction | capture queue rows | listed, of them the user's rules | block of S2's first request, bytes (words) | block of S4's first request | S2 asks for R1: results | S4 asks again | `eidnara_memory` create, revise | `eidnara_search` of the tool's memory, S1, S4 | `eidnara_reduce` offered; the mark | the marked output in requests until |");
    console.log("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for (const combo of COMBOS) {
        const c = f[`${h}-${combo}-r${rep}`] as Record<string, any>;
        if (!c || c.missing) {
            console.log(`| ${combo.split("").join(" ")} | missing |`);
            continue;
        }
        const calls = (c.calls ?? {}) as Record<string, number>;
        const listed = `${/(\d+) memor/.exec(c.listHead)?.[1] ?? "0"}, ${c.listBlockLines}`;
        const offered = String(c.toolsOffered.s3).includes("eidnara_reduce");
        const mark = offered ? (c.mark.called ? "yes; \"Queued: drop\"" : `yes; ${String(c.mark.answered).slice(0, 40)}`) : "no; no tool";
        const until = c.foldedAt > 0 ? `long turn ${c.outputLastSeenAtLongTurn} of ${c.longTurns}; the first summary stands at ${c.foldedAt}` : `${c.outputLastSeenAtLongTurn} of ${c.longTurns} long turns${calls.oc_compaction ? " (OpenCode's own compaction took it)" : " (to the end)"}`;
        console.log(
            `| ${combo.split("").join(" ")} | ${memoryCode(c.statusMemory.s4)} | ${compactionCode(c.statusCompaction.s4)} | ${calls.memory_capture ?? 0} | ${calls.history_summarizer ?? 0} | ${(calls.oc_compaction ?? 0) + (calls.pi_compaction ?? 0)} | ${queue(c.captureJobs)} | ${listed} | ${given(c.given.s2first)} | ${given(c.given.s4first)} | ${ask(c.search.askS2)} | ${ask(c.search.askS4)} | ${c.memoryCreate}, ${c.memoryRevise} | ${ask(c.search.stagingS1)}; ${ask(c.search.stagingS4)} | ${mark} | ${until} |`,
        );
    }
}
