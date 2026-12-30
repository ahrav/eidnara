// Seat h301: the share swept, as two small tables: by harness and window, the tip and each share, alone and with the
// fold's line over the room.
//   bun outside/h301/rig/sweep-pivot.ts <runs dir>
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
    return {
        answered: lines(join(dir, "turns.jsonl")).filter((t) => t.answered).length,
        person: Math.round(mean((r) => r.typed + r.answers + r.calls + r.results - (r.tagMarkTokens ?? 0))),
        rules: Math.round(mean((r) => r.rulesInBlock)),
    };
}
const SHARES = [30, 25, 20, 15, 10];
const CELLS: [string, number][] = [["pi", 16_000], ["pi", 20_000], ["pi", 24_000], ["pi", 32_000], ["opencode", 16_000], ["opencode", 20_000], ["opencode", 24_000], ["opencode", 32_000]];
for (const [title, pick] of [
    ["Turns of 100 answered on a request that held the typed message (the share alone, with the line)", (c: Row) => c.answered],
    ["The person's mean tokens in the request on which each turn was answered (the share alone, with the line)", (c: Row) => c.person],
    ["Rules of 29 in the block (the mean over the day)", (c: Row) => c.rules],
] as [string, (c: Row) => number][]) {
    console.log(`\n### ${title}\n`);
    console.log(`harness, window | tip | ${SHARES.map((s) => `${s}%`).join(" | ")}`);
    console.log(`---|---|${SHARES.map(() => "---").join("|")}`);
    for (const [harness, window] of CELLS) {
        const name = `${harness}-all-w${window}`;
        const tip = cell(join(root, "sweep-tip", name));
        const cols = SHARES.map((s) => {
            const a = cell(join(root, `sweep-s${s}`, name));
            const b = cell(join(root, `sweep-s${s}-room`, name));
            const x = a ? pick(a) : "-";
            const y = b ? pick(b) : "-";
            return title.startsWith("Rules") ? `${x}` : `${x}, ${y}`;
        });
        console.log(`${harness === "pi" ? "Pi" : "OpenCode"}, ${window} | ${tip ? pick(tip) : "-"} | ${cols.join(" | ")}`);
    }
}
