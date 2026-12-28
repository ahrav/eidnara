// Seat h213: the table of the result from run directories. One row a switch: the request before it, the first one
// behind it, the refusals and the turns without an answer, the block, the summaries, the cache, what the person is told.
//   bun research-outside/h213-switch/table.ts <runs dir> [<runs dir> ...] [--cells <name prefix>]
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { join } from "node:path";

type Json = Record<string, unknown>;
const lines = (dir: string, name: string): Json[] => {
    const plain = join(dir, name);
    const text = existsSync(plain) ? readFileSync(plain, "utf8") : existsSync(`${plain}.gz`) ? gunzipSync(readFileSync(`${plain}.gz`)).toString("utf8") : "";
    return text.split("\n").filter(Boolean).map((line) => JSON.parse(line) as Json);
};
const args = process.argv.slice(2);
const at = args.indexOf("--cells");
const prefix = at < 0 ? "" : (args[at + 1] ?? "");
const roots = args.filter((value, index) => at < 0 || (index !== at && index !== at + 1));
const n = (value: unknown): number => (typeof value === "number" ? value : 0);
const k = (value: number): string => (value >= 1000 ? `${(value / 1000).toFixed(1)}k` : String(value));
const rows: string[] = [];
const cells: string[] = [];
for (const root of roots) {
    for (const name of readdirSync(root).sort()) {
        const dir = join(root, name);
        if (!name.startsWith(prefix) || !existsSync(join(dir, "summary.json"))) continue;
        const summary = JSON.parse(readFileSync(join(dir, "summary.json"), "utf8")) as Json;
        const requests = lines(dir, "requests.jsonl").filter((r) => r.phase === "session" && r.kind === "main");
        const turns = lines(dir, "turns.jsonl");
        const ui = lines(dir, "ui.jsonl").filter((r) => r.phase === "session");
        const plan = String(summary.plan).split(",").map((entry) => ({ turn: Number(entry.slice(0, entry.indexOf(":"))), model: entry.slice(entry.indexOf(":") + 1) }));
        const unanswered = turns.filter((t) => t.latestSeen !== true).length;
        const folds = new Set(requests.filter((r) => r.historyChanged === true && n(r.turn) > 1).map((r) => n(r.turn))).size;
        cells.push(`| ${name} | ${String(summary.plan)} | ${n(summary.done)} | ${n(summary.refused)} | ${unanswered} | ${summary.firstRefused ?? "-"} | ${folds} | ${k(Math.max(0, ...requests.map((r) => n(r.tokens))))} |`);
        for (let index = 1; index < plan.length; index += 1) {
            const { turn, model } = plan[index] as { turn: number; model: string };
            const before = requests.filter((r) => n(r.turn) < turn).at(-1);
            const behind = requests.filter((r) => n(r.turn) >= turn);
            const firstBehind = behind[0];
            if (!before || !firstBehind) {
                rows.push(`| ${name} | ${turn} | ${plan[index - 1]?.model} > ${model} | the session ended ahead of the switch |`);
                continue;
            }
            const until = plan[index + 1]?.turn ?? Number.POSITIVE_INFINITY;
            const stay = behind.filter((r) => n(r.turn) < until);
            const refused = stay.filter((r) => r.status === 400);
            let lost = 0;
            for (const t of turns.filter((t) => n(t.turn) >= turn && n(t.turn) < until)) {
                if (t.latestSeen === true) break;
                lost += 1;
            }
            const firstOk = stay.find((r) => r.status === 200);
            const foldTurn = stay.find((r) => r.historyChanged === true);
            const told = ui.filter((r) => n(r.turn) >= turn && n(r.turn) <= turn + 1 && (r.method === "notify" || String(r.event).includes("toast")));
            const words = told.map((r) => String(r.message ?? (JSON.parse(String(r.properties ?? "{}")) as Json).message ?? "").slice(0, 38));
            const footer = ui.filter((r) => n(r.turn) === turn && r.method === "setStatus" && typeof r.text === "string").map((r) => String(r.text)).find((text) => /\d/.test(text) && !text.includes("--"));
            rows.push(
                `| ${name} | ${turn} | ${plan[index - 1]?.model} > ${model} | ${k(n(before.tokens))} | ${k(n(firstBehind.tokens))}/${k(n(firstBehind.window))} ${firstBehind.status} | ` +
                    `${refused.length} | ${lost} | ${k(n(before.blockBytes))}>${k(n(firstBehind.blockBytes))}${firstBehind.blockChanged ? " new" : " same"} | ` +
                    `${k(n(before.historyBytes))}>${k(n(firstBehind.historyBytes))}>${k(n(firstOk?.historyBytes))} | ${foldTurn ? n(foldTurn.turn) : "-"} | ` +
                    `${k(n(firstBehind.sameAsPreviousMain))}/${k(n(firstBehind.promptBytes))} | ${firstOk ? `${k(n(firstOk.cacheReadBytes))}/${k(n(firstOk.promptBytes))}` : "-"} | ` +
                    `${footer ?? "-"} | ${words.length ? [...new Set(words)].join(" / ") : "-"} |`,
            );
        }
    }
}
console.log("| cell | plan | turns done | requests refused | turns without an answer | first refused | turns with a new summary | largest request (tokens) |");
console.log("|---|---|---|---|---|---|---|---|");
for (const line of cells) console.log(line);
console.log("");
console.log("| cell | turn | switch | last request before (old model's count) | first request behind (new model's count / window, status) | refused before the next switch | turns in a row without an answer | block bytes | summary bytes: before > first behind > first accepted | first turn with a new summary | bytes equal to the request before / bytes of the prompt | first accepted: bytes read from the new model's cache / prompt | footer at the switch | the person is told |");
console.log("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
for (const line of rows) console.log(line);
