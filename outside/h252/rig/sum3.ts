// A run of steps in short: bun sum3.ts <label>...   (seat h252)
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h252.y1G6YZ";
const one = (t: unknown, n = 300): string => String(t ?? "").replace(/\s*\n\s*/g, " / ").slice(0, n);
const N = Number(process.env.N ?? 700);
for (const label of process.argv.slice(2)) {
    let o: Record<string, any>;
    try {
        o = JSON.parse(readFileSync(`${S}/out/${label}.json`, "utf8"));
    } catch {
        console.log(`== ${label}: no record`);
        continue;
    }
    console.log(`\n== ${label} (${o.cell}); ended ${o.ended ? "yes" : "NO"}; file at start ${JSON.stringify({ memory: o.userFileAtStart?.memory, compaction: o.userFileAtStart?.compaction, hs: o.userFileAtStart?.history_summarizer })}`);
    for (const s of o.steps) {
        const last = s.modelWasSent?.at(-1);
        const calls: Record<string, any>[] = s.ownCalls ?? [];
        const n: Record<string, number> = {};
        for (const c of calls) n[c.caller] = (n[c.caller] ?? 0) + 1;
        const cap = calls.filter((c) => c.caller === "memory_capture");
        const parts = [
            `${s.at} [${s.session ?? ""}] ${one(s.step, 110)}`,
            s.typed ? `typed "${one(s.typed, 90)}"` : "",
            s.answered !== undefined ? `answered "${one(s.answered, N)}"` : "",
            s.said !== undefined ? `said [${s.saidHas}] "${one(String(s.said).split("\n").filter((l: string) => !/^(Find one|Take one|Next page|\/eidnara|"block"|- Usage|- Boundary|- Coverage|- HistorySeg|- AWS|- Context|- Reclaim|- Reasoning|### |- Pending|- Wrapup|- Passes|- Daemon:|- User config|- Firings|- Best effort|- Pass reasons|- HistorySummarizer publish|- Plugin startup|- On disk)/.test(l.trim())).join("\n"), N)}"` : "",
            last ? `request: tools [${(last.eidnaraTools ?? []).join(",")}] block [${last.blockHas}] has [${last.requestHas}] guidance ${last.guidanceNames}` : "",
            calls.length ? `own calls ${JSON.stringify(n)}${cap.length ? `; capture requests held [${[...new Set(cap.flatMap((c) => String(c.requestHas).split(",")))].filter(Boolean).join(",")}], named memories [${[...new Set(cap.flatMap((c) => String(c.replyHas).split(",")))].filter(Boolean).join(",")}]` : ""}` : "",
            s.toldUnasked?.length ? `told ${one(JSON.stringify(s.toldUnasked), 600)}` : "",
            s.toldAtOpen?.length ? `told at open ${one(JSON.stringify(s.toldAtOpen), 600)}` : "",
            s.userFile ? `file now ${JSON.stringify({ memory: s.userFile.memory, compaction: s.userFile.compaction })}` : "",
        ].filter(Boolean);
        console.log(` ${parts.join(" | ")}`);
    }
    console.log(` store: ${JSON.stringify(o.store)} | ${one(o.daemonStatus, 400)}`);
}
