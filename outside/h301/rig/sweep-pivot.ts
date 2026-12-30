// Seat h301: the share swept, as three small tables: by harness and window, the tip and each share, alone and with
// the fold's line over the room. With a second argument (the suffix of a second run of every set of bounds, as `-b`)
// a count shows both runs where they differ (`88/90`), and a token figure is the mean of the two; how far the two
// runs of a cell stand apart is printed under each table.
//   bun outside/h301/rig/sweep-pivot.ts <runs dir> [<suffix of the second run>]
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
// biome-ignore lint/suspicious/noExplicitAny: rows of records.
type Row = Record<string, any>;
const root = process.argv[2] as string;
const second = process.argv[3];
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
for (const [title, pick, kind] of [
    ["Turns of 100 answered on a request that held the typed message (the share alone, with the line)", (c: Row) => c.answered, "count"],
    ["The person's mean tokens in the request on which each turn was answered (the share alone, with the line)", (c: Row) => c.person, "tokens"],
    ["Rules of 29 in the block (the mean over the day)", (c: Row) => c.rules, "rules"],
] as [string, (c: Row) => number, string][]) {
    console.log(`\n### ${title}\n`);
    console.log(`harness, window | tip | ${SHARES.map((s) => `${s}%`).join(" | ")}`);
    console.log(`---|---|${SHARES.map(() => "---").join("|")}`);
    const gaps: [number, string][] = [];
    const show = (run: string, name: string): string => {
        const a = cell(join(root, run, name));
        const b = second ? cell(join(root, `${run}${second}`, name)) : undefined;
        if (!a) return "-";
        const x = pick(a);
        if (!b) return `${x}`;
        const y = pick(b);
        const gap = kind === "tokens" ? (100 * Math.abs(x - y)) / Math.max(1, Math.min(x, y)) : Math.abs(x - y);
        gaps.push([gap, `${run} ${name}: ${x} and ${y}`]);
        if (kind === "tokens") return `${Math.round((x + y) / 2)}`;
        return x === y ? `${x}` : `${x}/${y}`;
    };
    for (const [harness, window] of CELLS) {
        const name = `${harness}-all-w${window}`;
        const cols = SHARES.map((s) => (kind === "rules" ? show(`sweep-s${s}`, name) : `${show(`sweep-s${s}`, name)}, ${show(`sweep-s${s}-room`, name)}`));
        console.log(`${harness === "pi" ? "Pi" : "OpenCode"}, ${window} | ${show("sweep-tip", name)} | ${cols.join(" | ")}`);
    }
    if (!second) continue;
    gaps.sort((x, y) => y[0] - x[0]);
    if (kind === "tokens") console.log(`\nThe two widest differences between the two runs of a cell: ${gaps.slice(0, 2).map((g) => `${g[0].toFixed(1)} percent (${g[1]})`).join("; ")}.`);
    else console.log(`\nThe two runs of a cell, of ${gaps.length} cells: alike in ${gaps.filter((g) => g[0] === 0).length}, 1 apart in ${gaps.filter((g) => g[0] === 1).length}, 2 apart in ${gaps.filter((g) => g[0] === 2).length}, 3 apart in ${gaps.filter((g) => g[0] === 3).length}, more in ${gaps.filter((g) => g[0] > 3).length}; the widest: ${gaps[0]?.[1]}.`);
}
