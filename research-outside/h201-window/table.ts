// Seat h201: reads the cells that cell.ts wrote and prints the tables of the result.
//   bun research-outside/h201-window/table.ts <runs dir> [<runs dir> ...] [--baseline <runs dir> ...]
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { join } from "node:path";

type Json = Record<string, any>;
/** The text of `path`, or of `path.gz` where the branch holds it packed. */
const text = (path: string): string =>
    existsSync(path) ? readFileSync(path, "utf8") : existsSync(`${path}.gz`) ? gunzipSync(readFileSync(`${path}.gz`)).toString("utf8") : "";
const lines = (path: string): Json[] => text(path).split("\n").filter((line) => line.length > 0).map((line) => JSON.parse(line) as Json);
const has = (path: string): boolean => existsSync(path) || existsSync(`${path}.gz`);
/** What the plugin's log says of a cell: from the log, or from the counts kept of it where the branch holds no log. */
const counts = (dir: string): { summaries: number; declined: number } => {
    const log = text(join(dir, "plugin.log"));
    if (log) return { summaries: (log.match(/"summary_begun":true/g) ?? []).length, declined: (log.match(/decision=declined/g) ?? []).length };
    const kept = text(join(dir, "plugin-counts.json"));
    return kept ? (JSON.parse(kept) as { summaries: number; declined: number }) : { summaries: 0, declined: 0 };
};
interface Cell {
    name: string; harness: string; arm: string; window: number; rules: number; dir: string;
    requests: Json[]; turns: Json[]; ui: Json[];
}
const cells: Cell[] = [];
const args = process.argv.slice(2);
const split = args.indexOf("--baseline");
const primary = split < 0 ? args : args.slice(0, split);
// Behind `--baseline`: runs whose `none` cells alone are read, for the harness's own parts.
for (const root of args.filter((a) => a !== "--baseline")) {
    for (const name of readdirSync(root)) {
        const match = /^(pi|opencode)-(on|off|none)-w(\d+)-r(\d+)$/.exec(name);
        const dir = join(root, name);
        if (!match || !has(join(dir, "requests.jsonl"))) continue;
        if (!primary.includes(root) && match[2] !== "none") continue;
        cells.push({
            name, harness: match[1] as string, arm: match[2] as string, window: Number(match[3]), rules: Number(match[4]), dir,
            requests: lines(join(dir, "requests.jsonl")), turns: lines(join(dir, "turns.jsonl")), ui: lines(join(dir, "ui.jsonl")),
        });
    }
}
const armOrder = ["none", "off", "on"];
cells.sort((a, b) => a.harness.localeCompare(b.harness) || a.window - b.window || armOrder.indexOf(a.arm) - armOrder.indexOf(b.arm) || a.rules - b.rules);
const main = (cell: Cell) => cell.requests.filter((r) => r.phase === "session" && r.kind === "main");
/** The request that the model answered in `turn`, else the last one of the turn. */
const at = (cell: Cell, turn: number): Json | undefined => {
    const rows = main(cell).filter((r) => r.turn === turn);
    return rows.filter((r) => r.status === 200).at(-1) ?? rows.at(-1);
};
const baseline = (cell: Cell): Json | undefined => {
    const none = cells.find((c) => c.harness === cell.harness && c.window === cell.window && c.arm === "none");
    return none ? at(none, 1) : undefined;
};
const k = (n: number | undefined) => (n === undefined ? "-" : n >= 10_000 ? `${(n / 1000).toFixed(1)}k` : String(n));
const pct = (n: number, of: number) => `${Math.round((100 * n) / of)}%`;
const tag = (row: Json | undefined, name: string, field: "tokens" | "bytes") => (row?.tags?.[name]?.[field] ?? 0) as number;

console.log("## Table 1. One line a cell: outcome over 300 turns\n");
console.log("harness | window | arm | rules | turns done | first cut | first refused | first unanswered | turns cut | turns unanswered | model requests | refused | passes in which the product began a summary | summaries the harness asked of the model | Pi compactions cancelled");
console.log("---|---|---|---|---|---|---|---|---|---|---|---|---|---|---");
for (const cell of cells) {
    const turns = cell.turns;
    const first = (test: (t: Json) => boolean) => turns.find(test)?.turn ?? "-";
    const ends = cell.ui.filter((u) => u.event === "compaction_end");
    const session = cell.requests.filter((r) => r.phase === "session");
    console.log([
        cell.harness, cell.window, cell.arm, cell.rules, turns.length,
        first((t) => t.latestSeen && !t.full), first((t) => t.refused > 0), first((t) => !t.latestSeen),
        turns.filter((t) => t.latestSeen && !t.full).length, turns.filter((t) => !t.latestSeen).length,
        session.length, session.filter((r) => r.status === 400).length,
        counts(cell.dir).summaries,
        session.filter((r) => r.kind === "aux" && /summariz/i.test(String(r.systemHead))).length,
        cell.harness === "pi" ? ends.filter((u) => u.aborted === true).length : "",
    ].join(" | "));
}

console.log("\n## Table 2. One line a cell: the request at turns 5, 50 and 300, in tokens\n");
console.log("harness | window | arm | rules | request | share of window | harness's system and tools | product's system text | product's tools | memory block | history summary | conversation | messages | max_tokens asked");
console.log("---|---|---|---|---|---|---|---|---|---|---|---|---|---|---");
for (const cell of cells) {
    const base = baseline(cell);
    const three = (pick: (row: Json) => string) => [5, 50, 300].map((turn) => { const row = at(cell, turn); return row ? pick(row) : "-"; }).join(" / ");
    const own = base ? base.systemTokens + base.toolsTokens : undefined;
    console.log([
        cell.harness, cell.window, cell.arm, cell.rules,
        three((r) => k(r.tokens)), three((r) => pct(r.tokens, cell.window)), k(own),
        base ? three((r) => k(r.systemTokens - base.systemTokens)) : "-",
        base ? three((r) => k(r.toolsTokens - base.toolsTokens)) : "-",
        three((r) => k(tag(r, "project-memory", "tokens"))), three((r) => k(tag(r, "session-history", "tokens"))),
        three((r) => k(r.messagesTokens - tag(r, "project-memory", "tokens") - tag(r, "session-history", "tokens"))),
        three((r) => String(r.messageCount)), three((r) => String(r.maxTokens)),
    ].join(" | "));
}
