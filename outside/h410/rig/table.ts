// The tables of seat h410 from the records: bun table.ts 1 | 2 | 3  (1: one harness an hour; 2: the order of two harnesses and the walk behind an install; 3: the edit alone and the sorting)
import { existsSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h410.rwXr";
const which = process.argv[2] ?? "1";
const read = (name: string): Record<string, unknown> | undefined => (existsSync(`${S}/out/${name}.json`) ? (JSON.parse(readFileSync(`${S}/out/${name}.json`, "utf8")) as Record<string, unknown>) : undefined);
const n = (v: unknown): string => Number(v).toLocaleString("en-US");
if (which === "1") {
    const f = JSON.parse(readFileSync(`${S}/out/fingerprints.json`, "utf8")) as Record<string, Record<string, any>>;
    const order = ["pi10", "pi11", "pi12", "pi12-w", "pi12-node", "pi91-no", "pi91-no-w", "pi91-yes", "pi80-no", "pi91-off-w", "pi12-off-w", "oc196", "oc196-w", "oc196x-w", "oc195-stop", "oc195", "oc195-w", "oc195-w-r2", "oc195-w-r3", "oc195-cure-w", "oc195-off-w"];
    console.log("| cell | harness | Eidnara's tools in the session | extraction requests; block of S2; block of S4 | Eidnara's summaries: requests, first at long turn | the harness's own summary: at long turn, requests | refused as too long | largest request, bytes; long turns | block and request behind the long session's first cut | `eidnara_reduce`: offered; requests behind the mark that still hold the 30,762 bytes | searches answered with the word; explicit writes applied | sessions opened with the notice of no copy |");
    console.log("|---|---|---|---|---|---|---|---|---|---|---|---|");
    for (const name of order) {
        const c = f[name];
        if (!c) continue;
        const tools = String(c.eidnaraToolsOffered).split(",").filter((t: string) => t.startsWith("eidnara_")).map((t: string) => t.replace("eidnara_", "")).join(" ") || "none";
        const found = (c.retrieval as string[]).filter((r) => /tamarisk|ostrava|wolfsbane|quillcheck/.test(r) && !/NO SUCH/.test(r)).length;
        const applied = (c.explicit as string[]).filter((r) => r === "applied").length;
        const notices = (c.toldAtOpen as string[]).filter((t) => /has no copy/.test(t)).length;
        console.log(`| \`${name}\` | ${c.harness} | ${tools} | ${c.capture.extractionRequests}; ${c.capture.s2Block}; ${c.capture.s4Block} | ${c.summarization.summarizerRequests}, ${c.summarization.firstSummaryAtLongTurn > 0 ? c.summarization.firstSummaryAtLongTurn : "none"} | ${c.summarization.harnessCompactionAtLongTurn ?? "none"}, ${c.summarization.harnessCompactionRequests} | ${c.summarization.refusedTooLong} | ${n(c.summarization.largestRequest)}; ${c.summarization.longTurns} | ${String(c.selection.afterFirstCutOfS3).replace("request holds", "request holds ")} | ${c.edit.toolOffered ? "yes" : "no"}; ${c.edit.requestsBehindTheMarkThatStillHoldTheOutput}${c.edit.outputLeftAtLongTurn ? `, gone at long turn ${c.edit.outputLeftAtLongTurn}` : ", never gone"} | ${found} of 4; ${applied} of 2 | ${notices} of ${(c.toldAtOpen as string[]).length} |`);
    }
}
if (which === "2") {
    console.log("| cell | sitting | harness | notice of no copy at its opening | Eidnara's summary requests; first summary at long turn of the sitting | requests of the sitting, bytes (s: summaries in the request) |");
    console.log("|---|---|---|---|---|---|");
    for (const name of ["mx-oc-pi12", "mx-pi12-oc", "mx-oc-pi91", "mx-pi91-oc", "up-pi91-pi12", "up-oc195-oc196", "up-pi91-pi12-r2", "up-oc195-oc196-r2"]) {
        const c = read(name) as { steps: Array<Record<string, any>> } | undefined;
        if (!c) continue;
        const opened = c.steps.filter((s) => Array.isArray(s.toldAtOpen));
        for (const w of c.steps.filter((s) => s.foldedAtLongTurn !== undefined)) {
            const sitting = String(w.step).split(":")[0] as string;
            const o = opened.find((s) => String(s.step).startsWith(sitting));
            const reqs = (w.turns as Array<{ requests: Array<{ bytes: number; summaryMarks: number }>; ownCalls: string[] }>).map((t) => `${t.requests.map((r) => `${n(r.bytes)}${r.summaryMarks > 0 ? ` s${r.summaryMarks}` : ""}`).join("+") || "none"}${t.ownCalls.some((x) => String(x).startsWith("refused-too-long")) ? " REFUSED" : ""}${t.ownCalls.some((x) => /_compaction/.test(String(x))) ? " (harness's summary)" : ""}`);
            console.log(`| \`${name}\` | ${sitting.split(" ")[0]} | ${sitting.split(" ")[1]?.replace(/[()]/g, "")} | ${o && (o.toldAtOpen as string[]).some((t) => /has no copy/.test(t)) ? "yes" : "no"} | ${w.callsByCaller.history_summarizer ?? 0}; ${w.foldedAtLongTurn > 0 ? w.foldedAtLongTurn : "none"} | ${reqs.join(", ")} |`);
        }
    }
}
if (which === "3") {
    console.log("| cell | host and the person's file | turns behind the mark before the pause | request behind the pause: tool output in it, bytes | status at the end |");
    console.log("|---|---|---|---|---|");
    for (const name of ["ed-pi12", "ed-pi91-no", "ed-pi91-off", "ed-pi12-off", "ed-oc196", "ed-oc195", "ed-pi12-r2", "ed-pi91-no-r2", "ed-pi91-off-r2", "ed-pi12-off-r2", "ed-oc196-r2", "ed-oc195-r2", "ed-pi12-off-r3", "ed-pi91-off-r3", "ed-pi91-no-r3", "ed-oc195-r3", "ed-pi12-off-r4", "ed-pi91-no-r4", "ed-oc195-r4"]) {
        const c = read(name) as { what: string; requests: string[]; steps: Array<Record<string, any>> } | undefined;
        if (!c?.requests) continue;
        const before = c.requests.filter((r) => r.startsWith("at once"));
        const after = c.requests.filter((r) => r.startsWith("320 s later") || r.startsWith("30 s apart"));
        const bytes = (r: string): string => `${/ (\d+)b toolOutput/.exec(r)?.[1]} bytes of request, ${/toolOutput=(\d+)b/.exec(r)?.[1]} of tool output`;
        const status = String(c.steps.find((s) => /status at the end/.test(String(s.step)))?.said ?? "").split("\n").filter((l) => /Usage|Pending|Reclaimable|Eidnara makes/.test(l)).map((l) => l.replace(/^- /, "").trim()).join("; ");
        console.log(`| \`${name}\` | ${c.what} | ${before.length}: last ${bytes(before.at(-1) as string)} | ${bytes(after[0] as string)} | ${status} |`);
    }
    console.log("");
    console.log("| cell | harness | sorting requests | block of the new session: bytes; rules of s001 to s030; remarks of e001 to e030 | ids in the block's order |");
    console.log("|---|---|---|---|---|");
    for (const name of ["so-pi12", "so-pi12-r2", "so-pi91-no", "so-pi91-no-r2", "so-oc196", "so-oc196-r2", "so-oc195", "so-oc195-r2"]) {
        const c = read(name) as Record<string, any> | undefined;
        if (!c?.blockOfS3) continue;
        console.log(`| \`${name}\` | ${c.harnessVersion} | ${c.sortingRequests ?? "?"} | S3: ${n(c.blockOfS3.bytes)}; ${c.blockOfS3.standingRules}; ${c.blockOfS3.remarks}. S4: ${c.blockOfS4 ? `${n(c.blockOfS4.bytes)}; ${c.blockOfS4.standingRules}; ${c.blockOfS4.remarks}` : "?"} | ${c.blockOfS3.order} |`);
    }
}
