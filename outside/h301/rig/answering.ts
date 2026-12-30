// Seat h301: the request on which the model gave its last answer of each turn, for a cell run to its hundredth turn
// whatever was answered (`--give-up 100`): how many of them held none of the person's typed words.
//   bun outside/h301/rig/answering.ts <cell dir> [<cell dir> ...]
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
// biome-ignore lint/suspicious/noExplicitAny: rows of records.
type Row = Record<string, any>;
const text = (path: string): string => (existsSync(path) ? readFileSync(path, "utf8") : existsSync(`${path}.gz`) ? gunzipSync(readFileSync(`${path}.gz`)).toString("utf8") : "");
const lines = (path: string): Row[] => text(path).split("\n").filter((l) => l.length > 0).map((l) => JSON.parse(l) as Row);
for (const dir of process.argv.slice(2)) {
    const last = new Map<number, Row>();
    const requests = lines(join(dir, "requests.jsonl")).filter((r) => r.phase === "session" && r.turn <= 1000);
    for (const r of requests) if (r.kind === "main" && r.status === 200) last.set(r.turn, r);
    const rows = [...last.values()];
    const mean = (f: (r: Row) => number) => Math.round(rows.reduce((s, r) => s + f(r), 0) / Math.max(1, rows.length));
    const turns = lines(join(dir, "turns.jsonl"));
    const log = text(join(dir, "plugin.log"));
    const counts = JSON.parse(text(join(dir, "plugin-counts.json")) || "{}") as Row;
    const toasts = lines(join(dir, "ui.jsonl")).filter((u) => u.turn <= 1000 && (u.method === "notify" || /toast/.test(String(u.event ?? "")))).length;
    console.log(
        `${dir.split("/").slice(-2).join("/")}: ${rows.length} turns with an answered request; whole answer on a request with the typed message in ${turns.filter((t) => t.answered).length}; ` +
            `the last answered request held no typed word in ${rows.filter((r) => r.typed === 0).length}; refused requests ${requests.filter((r) => r.status === 400).length} of ${requests.length}; ` +
            `means: request ${mean((r) => r.tokens)}, typed ${mean((r) => r.typed)}, file results ${mean((r) => r.results)}, summaries ${mean((r) => r.messageTags?.["session-history"] ?? 0)}, rules in the block ${mean((r) => r.rulesInBlock)}; ` +
            `summaries begun ${log ? (log.match(/"summary_begun":true/g) ?? []).length : (counts.summariesBegun ?? "?")}; notices ${toasts}; largest request ${Math.max(...requests.filter((r) => r.kind === "main").map((r) => r.tokens as number))}`,
    );
}
