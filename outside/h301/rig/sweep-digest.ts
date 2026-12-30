// Seat h301: the share swept. For the arm with the four on at the windows where the rule bites, each share alone
// and with the fold's line over the room: the turns answered on the typed message, the turns whose answering request
// held no typed word, the person's mean tokens in the answering request of every turn, and the rules in the block.
//   bun outside/h301/rig/sweep-digest.ts <runs dir>
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
// biome-ignore lint/suspicious/noExplicitAny: rows of records.
type Row = Record<string, any>;
const root = process.argv[2] as string;
const text = (path: string): string => (existsSync(path) ? readFileSync(path, "utf8") : existsSync(`${path}.gz`) ? gunzipSync(readFileSync(`${path}.gz`)).toString("utf8") : "");
const lines = (path: string): Row[] => text(path).split("\n").filter((l) => l.length > 0).map((l) => JSON.parse(l) as Row);
function cell(dir: string) {
    if (text(join(dir, "summary.json")) === "") return undefined;
    const requests = lines(join(dir, "requests.jsonl")).filter((r) => r.phase === "session" && r.turn <= 1000);
    const last = new Map<number, Row>();
    for (const r of requests) if (r.kind === "main" && r.status === 200) last.set(r.turn, r);
    const rows = [...last.values()];
    const mean = (f: (r: Row) => number) => rows.reduce((s, r) => s + f(r), 0) / Math.max(1, rows.length);
    const first = requests.find((r) => r.kind === "main" && r.turn === 1);
    return {
        answered: lines(join(dir, "turns.jsonl")).filter((t) => t.answered).length,
        untyped: rows.filter((r) => r.typed === 0).length,
        refused: requests.filter((r) => r.status === 400).length,
        person: Math.round(mean((r) => r.typed + r.answers + r.calls + r.results - (r.tagMarkTokens ?? 0))),
        request: Math.round(mean((r) => r.tokens)),
        rules: Math.round(mean((r) => r.rulesInBlock)),
        first: first?.tokens as number,
    };
}
console.log("harness, window | bounds | first request, tokens (% of window) | turns answered on the typed message | turns whose answering request held no typed word | refused requests | person's mean tokens | mean request | rules in the block");
console.log("---|---|---|---|---|---|---|---|---");
for (const harness of ["pi", "opencode"])
    for (const window of [16_000, 20_000, 24_000, 32_000]) {
        const name = `${harness}-all-w${window}`;
        const rowsOf: [string, string][] = [["tip", "sweep-tip"]];
        for (const s of [30, 25, 20, 15, 10]) {
            rowsOf.push([`share ${s}%`, `sweep-s${s}`]);
            rowsOf.push([`share ${s}% and the line`, `sweep-s${s}-room`]);
        }
        for (const [label, run] of rowsOf) {
            const c = cell(join(root, run, name));
            if (!c) continue;
            console.log([`${harness === "pi" ? "Pi" : "OpenCode"}, ${window}`, label, `${c.first} (${Math.round((100 * c.first) / window)}%)`, c.answered, c.untyped, c.refused, c.person, c.request, c.rules].join(" | "));
        }
    }
