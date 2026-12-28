// Seat h201: one line a cell, the tip beside the prototype.
//   bun research-outside/h201-window/compare.ts <tip runs dir>[,<tip runs dir>...] <prototype runs dir>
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
const [tipRoots, protoRoot] = [String(process.argv[2]).split(","), String(process.argv[3])];
const find = (roots: string[], name: string) => roots.map((root) => join(root, name)).find((dir) => has(join(dir, "turns.jsonl")));
const tag = (row: Json, name: string) => (row.tags?.[name]?.tokens ?? 0) as number;
function read(dir: string | undefined) {
    if (!dir) return undefined;
    const turns = lines(join(dir, "turns.jsonl"));
    const served = lines(join(dir, "requests.jsonl")).filter((r) => r.phase === "session" && r.kind === "main" && r.status === 200);
    const log = counts(dir);
    const mean = (pick: (r: Json) => number) => Math.round(served.reduce((sum, r) => sum + pick(r), 0) / Math.max(1, served.length));
    return {
        answered: turns.filter((t) => t.latestSeen).length,
        cut: turns.filter((t) => t.latestSeen && !t.full).length,
        summaries: log.summaries,
        declined: log.declined,
        block: Math.max(0, ...served.map((r) => tag(r, "project-memory"))),
        withBlock: served.filter((r) => tag(r, "project-memory") > 0).length,
        conversation: mean((r) => r.messagesTokens - tag(r, "project-memory") - tag(r, "session-history")),
        messages: mean((r) => r.messageCount),
        request: mean((r) => r.tokens),
        minMax: Math.min(...served.map((r) => r.maxTokens as number)),
    };
}
console.log("harness | window | arm | rules | turns answered | turns cut | summaries begun | passes declined | block, tokens | requests with the block | conversation, mean tokens | messages, mean | request, mean tokens | least max_tokens");
console.log("---|---|---|---|---|---|---|---|---|---|---|---|---|---");
const names = readdirSync(protoRoot).filter((name) => /^(pi|opencode)-(on|off)-w\d+-r\d+$/.test(name));
const key = (name: string) => {
    const m = /^(pi|opencode)-(on|off)-w(\d+)-r(\d+)$/.exec(name) as RegExpExecArray;
    return [m[1], Number(m[3]), m[2] === "off" ? 0 : 1, Number(m[4])] as const;
};
names.sort((a, b) => {
    const [x, y] = [key(a), key(b)];
    return x[0].localeCompare(y[0]) || x[1] - y[1] || x[2] - y[2] || x[3] - y[3];
});
for (const name of names) {
    const [tip, proto] = [read(find(tipRoots, name)), read(find([protoRoot], name))];
    if (!tip || !proto) continue;
    const [harness, window, on, rules] = key(name);
    const pair = (pick: (cell: NonNullable<typeof tip>) => number) => (pick(tip) === pick(proto) ? String(pick(tip)) : `${pick(tip)} → ${pick(proto)}`);
    console.log([
        harness, window, on ? "on" : "off", rules,
        pair((c) => c.answered), pair((c) => c.cut), pair((c) => c.summaries), pair((c) => c.declined), pair((c) => c.block),
        pair((c) => c.withBlock), pair((c) => c.conversation), pair((c) => c.messages), pair((c) => c.request), pair((c) => c.minMax),
    ].join(" | "));
}
