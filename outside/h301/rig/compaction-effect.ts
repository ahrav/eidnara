// Seat h301: what the harness's own compaction did to the next request: for every summary request of the harness
// (a request with no tool), the main request before it and the main request after it.
//   bun outside/h301/rig/compaction-effect.ts <cell dir> [<cell dir> ...]
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
// biome-ignore lint/suspicious/noExplicitAny: rows of records.
type Row = Record<string, any>;
const text = (path: string): string => (existsSync(path) ? readFileSync(path, "utf8") : existsSync(`${path}.gz`) ? gunzipSync(readFileSync(`${path}.gz`)).toString("utf8") : "");
for (const dir of process.argv.slice(2)) {
    const rows = text(join(dir, "requests.jsonl")).split("\n").filter((l) => l.length > 0).map((l) => JSON.parse(l) as Row).filter((r) => r.phase === "session" && r.turn <= 1000);
    let summaries = 0;
    let unchanged = 0;
    let summaryTokens = 0;
    let wastedTokens = 0;
    for (let i = 0; i < rows.length; i += 1) {
        const r = rows[i] as Row;
        // A title request is small; a summary request carries the conversation.
        if (r.kind !== "aux" || r.tokens < 1_500) continue;
        summaries += 1;
        summaryTokens += r.tokens;
        const before = rows.slice(0, i).reverse().find((x) => x.kind === "main");
        const after = rows.slice(i + 1).find((x) => x.kind === "main");
        if (before && after && after.tokens >= before.tokens * 0.98 && after.messageCount >= before.messageCount) {
            unchanged += 1;
            wastedTokens += r.tokens;
        }
    }
    console.log(`${dir.split("/").slice(-2).join("/")}: ${summaries} summary requests of the harness (${summaryTokens} tokens); behind ${unchanged} of them the next request was no smaller than the one before (${wastedTokens} tokens of summary requests); ${rows.length} model requests in the day`);
}
